//! One conversation with the Discord app.
use crate::{permit::{Proof, REDIRECT}, wire::{self, CLOSE, FRAME, HANDSHAKE, PING, PONG}};
use kaleido_application::{CallError, CallObserver};
use kaleido_domain::{Call, CallAction};
use serde_json::{Value, json};
use std::{collections::HashMap, time::Duration};
use tokio::{io::{AsyncRead, AsyncWrite, WriteHalf, split}, sync::{mpsc, oneshot}, task::JoinHandle, time::timeout};

/// Only the user's own voice: no messages, friends or servers.
const SCOPES: [&str; 3] = ["rpc", "rpc.voice.read", "rpc.voice.write"];
const PATIENCE: Duration = Duration::from_secs(10);
/// The user has to read a question and answer it.
const CONSENT: Duration = Duration::from_secs(120);
const INVALID_APP: i64 = 4000;
const NOT_ALLOWED: [i64; 4] = [4006, 4009, 5000, 5001];

/// Something to do, and where to say how it went.
#[derive(Debug)]
pub(crate) struct Order {
    pub(crate) action: CallAction,
    pub(crate) reply: oneshot::Sender<Result<(), CallError>>,
}

pub(crate) struct Session<S> {
    writer: WriteHalf<S>,
    incoming: mpsc::UnboundedReceiver<(u32, Value)>,
    reader: JoinHandle<()>,
    last_nonce: u64,
}

impl<S> Drop for Session<S> {
    fn drop(&mut self) {
        self.reader.abort();
    }
}

impl<S: AsyncRead + AsyncWrite + Send + 'static> Session<S> {
    pub(crate) async fn open(stream: S, app_id: &str) -> Result<Self, CallError> {
        let (mut read, writer) = split(stream);
        let (outgoing, incoming) = mpsc::unbounded_channel();
        // Reading apart means a frame is never abandoned halfway.
        let reader = tokio::spawn(async move {
            while let Ok(frame) = wire::read(&mut read).await {
                if outgoing.send(frame).is_err() {
                    break;
                }
            }
        });
        let mut session = Self { writer, incoming, reader, last_nonce: 0 };
        session.write(HANDSHAKE, &json!({ "v": 1, "client_id": app_id })).await?;
        let ready = timeout(PATIENCE, session.next()).await.map_err(|_| CallError::Unreachable)??;
        if ready["evt"] == "READY" { Ok(session) } else { Err(problem(&ready)) }
    }

    /// Discord shows the user what is asked for and returns a code if they agree.
    pub(crate) async fn authorize(&mut self, app_id: &str, proof: &Proof) -> Result<String, CallError> {
        let arguments = json!({
            "client_id": app_id, "scopes": SCOPES, "redirect_uri": REDIRECT, "code_challenge": proof.challenge(), "code_challenge_method": "S256",
        });
        let data = self.request("AUTHORIZE", arguments, CONSENT).await?;
        data["code"].as_str().map(String::from).ok_or(CallError::NotAllowed)
    }

    pub(crate) async fn authenticate(&mut self, token: &str) -> Result<(), CallError> {
        self.request("AUTHENTICATE", json!({ "access_token": token }), PATIENCE).await.map(drop)
    }

    /// Reports the call and carries out orders until either side leaves.
    pub(crate) async fn follow(&mut self, mut orders: mpsc::UnboundedReceiver<Order>, observer: &dyn CallObserver) {
        let mut voice = Voice::default();
        let mut waiting: HashMap<String, oneshot::Sender<Result<(), CallError>>> = HashMap::new();
        for event in ["VOICE_CHANNEL_SELECT", "VOICE_SETTINGS_UPDATE"] {
            if self.send("SUBSCRIBE", Some(event), json!({})).await.is_err() {
                return;
            }
        }
        for question in ["GET_VOICE_SETTINGS", "GET_SELECTED_VOICE_CHANNEL"] {
            if self.send(question, None, json!({})).await.is_err() {
                return;
            }
        }
        loop {
            tokio::select! {
                // Only the wait can be interrupted, never an answer halfway written.
                frame = self.incoming.recv() => {
                    let message = match self.digest(frame).await {
                        Ok(Some(message)) => message,
                        Ok(None) => continue,
                        Err(_) => break,
                    };
                    if let Some(reply) = message["nonce"].as_str().and_then(|nonce| waiting.remove(nonce)) {
                        let _ = reply.send(if message["evt"] == "ERROR" { Err(problem(&message)) } else { Ok(()) });
                    }
                    let before = voice.call();
                    // A new channel arrives as an identifier; its name has to be asked for.
                    if voice.read(&message) && self.send("GET_SELECTED_VOICE_CHANNEL", None, json!({})).await.is_err() {
                        break;
                    }
                    let now = voice.call();
                    if now != before {
                        observer.call_changed(now);
                    }
                }
                order = orders.recv() => {
                    let Some(Order { action, reply }) = order else { break };
                    let (command, arguments) = translate(action);
                    match self.send(command, None, arguments).await {
                        Ok(nonce) => drop(waiting.insert(nonce, reply)),
                        Err(error) => {
                            let _ = reply.send(Err(error));
                            break;
                        }
                    }
                }
            }
        }
        if voice.call().is_some() {
            observer.call_changed(None);
        }
    }

    async fn request(&mut self, command: &str, arguments: Value, patience: Duration) -> Result<Value, CallError> {
        let nonce = self.send(command, None, arguments).await?;
        let answer = async {
            loop {
                let message = self.next().await?;
                if message["nonce"] == nonce {
                    return if message["evt"] == "ERROR" { Err(problem(&message)) } else { Ok(message["data"].clone()) };
                }
            }
        };
        timeout(patience, answer).await.map_err(|_| CallError::Unreachable)?
    }

    async fn send(&mut self, command: &str, event: Option<&str>, arguments: Value) -> Result<String, CallError> {
        self.last_nonce += 1;
        let nonce = self.last_nonce.to_string();
        let mut message = json!({ "cmd": command, "args": arguments, "nonce": nonce });
        if let Some(event) = event {
            message["evt"] = event.into();
        }
        self.write(FRAME, &message).await?;
        Ok(nonce)
    }

    async fn write(&mut self, operation: u32, body: &Value) -> Result<(), CallError> {
        wire::write(&mut self.writer, operation, body).await.map_err(|_| CallError::NotRunning)
    }

    /// The next message, answering pings on the way.
    async fn next(&mut self) -> Result<Value, CallError> {
        loop {
            let frame = self.incoming.recv().await;
            if let Some(message) = self.digest(frame).await? {
                return Ok(message);
            }
        }
    }

    async fn digest(&mut self, frame: Option<(u32, Value)>) -> Result<Option<Value>, CallError> {
        match frame {
            Some((PING, body)) => self.write(PONG, &body).await.map(|()| None),
            Some((CLOSE, body)) => Err(problem(&json!({ "data": body }))),
            Some((FRAME, body)) => Ok(Some(body)),
            Some(_) => Ok(None),
            None => Err(CallError::NotRunning),
        }
    }
}

/// What Discord has said so far.
#[derive(Default)]
struct Voice {
    channel: Option<(String, String)>,
    is_muted: bool,
    is_deafened: bool,
}

impl Voice {
    /// Learns from a message. Returns true when the name of the channel is still missing.
    fn read(&mut self, message: &Value) -> bool {
        let data = &message["data"];
        let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
        if message["evt"] == "ERROR" {
            return false;
        }
        match (message["cmd"].as_str(), message["evt"].as_str()) {
            (Some("GET_SELECTED_VOICE_CHANNEL"), _) => self.channel = data["id"].as_str().map(|id| (id.into(), text(&data["name"]))),
            (_, Some("VOICE_CHANNEL_SELECT")) if message["cmd"] == "DISPATCH" => {
                let id = data["channel_id"].as_str();
                if id != self.channel.as_ref().map(|(id, _)| id.as_str()) {
                    self.channel = id.map(|id| (id.into(), String::new()));
                    return id.is_some();
                }
            }
            (Some("GET_VOICE_SETTINGS" | "SET_VOICE_SETTINGS"), _) | (Some("DISPATCH"), Some("VOICE_SETTINGS_UPDATE")) => {
                self.is_muted = data["mute"].as_bool().unwrap_or(self.is_muted);
                self.is_deafened = data["deaf"].as_bool().unwrap_or(self.is_deafened);
            }
            _ => {}
        }
        false
    }

    fn call(&self) -> Option<Call> {
        let (channel_id, channel) = self.channel.clone()?;
        // Whoever hears nobody is not heard either, whatever the other switch says.
        Some(Call { channel_id, channel, is_muted: self.is_muted || self.is_deafened, is_deafened: self.is_deafened })
    }
}

fn translate(action: CallAction) -> (&'static str, Value) {
    match action {
        CallAction::Mute => ("SET_VOICE_SETTINGS", json!({ "mute": true })),
        CallAction::Unmute => ("SET_VOICE_SETTINGS", json!({ "mute": false, "deaf": false })),
        CallAction::Deafen => ("SET_VOICE_SETTINGS", json!({ "deaf": true })),
        CallAction::Undeafen => ("SET_VOICE_SETTINGS", json!({ "deaf": false })),
        CallAction::Leave => ("SELECT_VOICE_CHANNEL", json!({ "channel_id": null })),
    }
}

fn problem(message: &Value) -> CallError {
    match message["data"]["code"].as_i64() {
        Some(INVALID_APP) => CallError::UnknownApp,
        Some(code) if NOT_ALLOWED.contains(&code) => CallError::NotAllowed,
        _ => CallError::Failed(message["data"]["message"].as_str().unwrap_or("unexpected answer").into()),
    }
}
