//! One conversation with OBS, version 5 of its protocol.
use base64::{Engine, engine::general_purpose::STANDARD};
use futures_util::{SinkExt, StreamExt};
use kaleido_application::{StudioError, StudioObserver};
use kaleido_domain::{Studio, StudioAction};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, net::{Ipv4Addr, SocketAddr}, time::Duration};
use tokio::{net::TcpStream, sync::{mpsc, oneshot}, time::timeout};
use tokio_tungstenite::{WebSocketStream, client_async, tungstenite::{Error, Message}};

const HELLO: u64 = 0;
const IDENTIFY: u64 = 1;
const IDENTIFIED: u64 = 2;
const EVENT: u64 = 5;
const REQUEST: u64 = 6;
const RESPONSE: u64 = 7;
/// Only recordings and streams: no scenes, sources or audio.
const OUTPUTS: u32 = 1 << 6;
const WRONG_PASSWORD: u16 = 4009;
const PATIENCE: Duration = Duration::from_secs(5);

type Reply = oneshot::Sender<Result<(), StudioError>>;

/// Something to do, and where to say how it went.
#[derive(Debug)]
pub(crate) struct Order {
    pub(crate) action: StudioAction,
    pub(crate) reply: Reply,
}

pub(crate) struct Session {
    socket: WebSocketStream<TcpStream>,
    last_id: u64,
    pub(crate) studio: Studio,
}

impl Session {
    pub(crate) async fn open(address: (Ipv4Addr, u16), password: Option<&str>) -> Result<Self, StudioError> {
        timeout(PATIENCE, Self::greet(address, password)).await.map_err(|_| StudioError::Unreachable)?
    }

    async fn greet(address: (Ipv4Addr, u16), password: Option<&str>) -> Result<Self, StudioError> {
        let address = SocketAddr::from(address);
        let stream = TcpStream::connect(address).await.map_err(|_| StudioError::NotRunning)?;
        let (socket, _) = client_async(format!("ws://{address}"), stream).await.map_err(|_| StudioError::NotRunning)?;
        let mut session = Self { socket, last_id: 0, studio: Studio::default() };
        let hello = session.expect(HELLO).await?;
        let mut identity = json!({ "rpcVersion": 1, "eventSubscriptions": OUTPUTS });
        if let (Some(salt), Some(challenge)) = (hello["authentication"]["salt"].as_str(), hello["authentication"]["challenge"].as_str()) {
            let password = password.filter(|password| !password.is_empty()).ok_or(StudioError::WrongPassword)?;
            identity["authentication"] = proof(password, salt, challenge).into();
        }
        session.send(IDENTIFY, identity).await?;
        session.expect(IDENTIFIED).await?;
        session.studio = Studio { is_recording: session.is_active("GetRecordStatus").await?, is_live: session.is_active("GetStreamStatus").await? };
        Ok(session)
    }

    /// Reports changes and carries out orders until either side leaves.
    pub(crate) async fn follow(&mut self, mut orders: mpsc::UnboundedReceiver<Order>, observer: &dyn StudioObserver) {
        let mut waiting: HashMap<String, Reply> = HashMap::new();
        loop {
            tokio::select! {
                message = self.socket.next() => {
                    let Ok(message) = read(message) else { break };
                    let Some((operation, data)) = message else { continue };
                    if operation == RESPONSE && let Some(reply) = data["requestId"].as_str().and_then(|id| waiting.remove(id)) {
                        let _ = reply.send(outcome(&data));
                    }
                    if operation == EVENT && self.learn(&data) {
                        observer.studio_changed(self.studio);
                    }
                }
                order = orders.recv() => {
                    let Some(Order { action, reply }) = order else { break };
                    match self.request(command(action)).await {
                        Ok(id) => drop(waiting.insert(id, reply)),
                        Err(error) => {
                            let _ = reply.send(Err(error));
                            break;
                        }
                    }
                }
            }
        }
    }

    /// Returns true when something changed.
    fn learn(&mut self, event: &Value) -> bool {
        let before = self.studio;
        // While it starts or stops the output already counts as active or inactive.
        let is_active = event["eventData"]["outputActive"].as_bool();
        match (event["eventType"].as_str(), is_active) {
            (Some("RecordStateChanged"), Some(active)) => self.studio.is_recording = active,
            (Some("StreamStateChanged"), Some(active)) => self.studio.is_live = active,
            _ => {}
        }
        self.studio != before
    }

    async fn is_active(&mut self, question: &str) -> Result<bool, StudioError> {
        let id = self.request(question).await?;
        loop {
            let (operation, data) = self.next().await?;
            if operation == EVENT {
                self.learn(&data);
            } else if operation == RESPONSE && data["requestId"] == id {
                outcome(&data)?;
                return Ok(data["responseData"]["outputActive"].as_bool().unwrap_or_default());
            }
        }
    }

    async fn request(&mut self, name: &str) -> Result<String, StudioError> {
        self.last_id += 1;
        let id = self.last_id.to_string();
        self.send(REQUEST, json!({ "requestType": name, "requestId": id })).await?;
        Ok(id)
    }

    async fn send(&mut self, operation: u64, data: Value) -> Result<(), StudioError> {
        self.socket.send(Message::text(json!({ "op": operation, "d": data }).to_string())).await.map_err(|_| StudioError::NotRunning)
    }

    async fn expect(&mut self, wanted: u64) -> Result<Value, StudioError> {
        let (operation, data) = self.next().await?;
        if operation == wanted { Ok(data) } else { Err(StudioError::Failed("unexpected answer".into())) }
    }

    async fn next(&mut self) -> Result<(u64, Value), StudioError> {
        loop {
            if let Some(message) = read(self.socket.next().await)? {
                return Ok(message);
            }
        }
    }
}

/// None for frames that carry nothing for us, such as pings.
fn read(message: Option<Result<Message, Error>>) -> Result<Option<(u64, Value)>, StudioError> {
    match message {
        Some(Ok(Message::Text(text))) => {
            let mut body: Value = serde_json::from_str(&text).map_err(|_| StudioError::Failed("unexpected answer".into()))?;
            Ok(body["op"].as_u64().map(|operation| (operation, body["d"].take())))
        }
        Some(Ok(Message::Close(Some(frame)))) if u16::from(frame.code) == WRONG_PASSWORD => Err(StudioError::WrongPassword),
        Some(Ok(Message::Close(_)) | Err(_)) | None => Err(StudioError::NotRunning),
        Some(Ok(_)) => Ok(None),
    }
}

fn outcome(response: &Value) -> Result<(), StudioError> {
    let status = &response["requestStatus"];
    if status["result"] == true {
        return Ok(());
    }
    Err(StudioError::Failed(status["comment"].as_str().map_or_else(|| format!("code {}", status["code"]), String::from)))
}

fn command(action: StudioAction) -> &'static str {
    match action {
        StudioAction::StartRecording => "StartRecord",
        StudioAction::StopRecording => "StopRecord",
        StudioAction::StartStream => "StartStream",
        StudioAction::StopStream => "StopStream",
    }
}

pub(crate) fn proof(password: &str, salt: &str, challenge: &str) -> String {
    let secret = STANDARD.encode(Sha256::digest(format!("{password}{salt}")));
    STANDARD.encode(Sha256::digest(format!("{secret}{challenge}")))
}
