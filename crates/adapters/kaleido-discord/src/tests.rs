//! The whole conversation against an invented Discord.
use crate::{DiscordLink, wire::{self, CLOSE, FRAME, HANDSHAKE, PING, PONG}};
use kaleido_application::{CallError, CallLink, CallObserver};
use kaleido_domain::{Call, CallAction};
use serde_json::{Value, json};
use std::sync::Arc;
use tokio::{io::{AsyncReadExt, AsyncWriteExt, DuplexStream, duplex}, net::TcpListener, sync::mpsc};

#[derive(Debug, PartialEq)]
enum News {
    Call(Option<Call>),
    Permit(String),
    Closed,
}

struct Listener(mpsc::UnboundedSender<News>);

impl CallObserver for Listener {
    fn call_changed(&self, call: Option<Call>) {
        let _ = self.0.send(News::Call(call));
    }
    fn permit_changed(&self, permit: String) {
        let _ = self.0.send(News::Permit(permit));
    }
    fn call_link_closed(&self) {
        let _ = self.0.send(News::Closed);
    }
}

/// Answers one token request and returns its body.
async fn token_server(status: &'static str) -> (String, tokio::task::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let task = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let (mut request, mut buffer) = (String::new(), [0; 4096]);
        while !request.contains("client_id") {
            let count = stream.read(&mut buffer).await.unwrap();
            request.push_str(&String::from_utf8_lossy(&buffer[..count]));
        }
        let body = r#"{"access_token":"access","refresh_token":"next"}"#;
        let answer = format!("HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
        stream.write_all(answer.as_bytes()).await.unwrap();
        request.split_once("\r\n\r\n").unwrap().1.to_owned()
    });
    (address, task)
}

struct Discord(DuplexStream);

impl Discord {
    async fn hear(&mut self) -> Value {
        wire::read(&mut self.0).await.unwrap().1
    }
    async fn say(&mut self, body: Value) {
        wire::write(&mut self.0, FRAME, &body).await.unwrap();
    }
    /// Reads a request and answers it.
    async fn answer(&mut self, command: &str, data: Value) -> Value {
        let request = self.hear().await;
        assert_eq!(request["cmd"], command);
        self.say(json!({ "cmd": command, "nonce": request["nonce"], "data": data })).await;
        request
    }
    async fn greet(&mut self) {
        let (operation, hello) = wire::read(&mut self.0).await.unwrap();
        assert_eq!((operation, &hello["client_id"]), (HANDSHAKE, &json!("123")));
        self.say(json!({ "cmd": "DISPATCH", "evt": "READY", "data": {} })).await;
    }
    async fn event(&mut self, name: &str, data: Value) {
        self.say(json!({ "cmd": "DISPATCH", "evt": name, "data": data })).await;
    }
}

fn pair() -> (DuplexStream, Discord, Arc<Listener>, mpsc::UnboundedReceiver<News>) {
    let (ours, theirs) = duplex(64 * 1024);
    let (sender, news) = mpsc::unbounded_channel();
    (ours, Discord(theirs), Arc::new(Listener(sender)), news)
}

fn call(channel: &str, is_muted: bool) -> News {
    News::Call(Some(Call { channel_id: "7".into(), channel: channel.into(), is_muted, is_deafened: false }))
}

#[tokio::test]
async fn a_call_is_followed_and_controlled() {
    let (stream, mut discord, listener, mut news) = pair();
    let (server, request) = token_server("200 OK").await;
    let script = tokio::spawn(async move {
        discord.greet().await;
        let asked = discord.answer("AUTHORIZE", json!({ "code": "c0de" })).await;
        assert_eq!(asked["args"]["scopes"], json!(["rpc", "rpc.voice.read", "rpc.voice.write"]));
        assert_eq!(asked["args"]["response_type"], "code");
        assert!(asked["args"].get("redirect_uri").is_none());
        assert_eq!(discord.answer("AUTHENTICATE", json!({})).await["args"]["access_token"], "access");
        for _ in 0..2 {
            discord.answer("SUBSCRIBE", json!({})).await;
        }
        discord.answer("GET_VOICE_SETTINGS", json!({ "mute": false, "deaf": false })).await;
        discord.answer("GET_SELECTED_VOICE_CHANNEL", Value::Null).await;
        wire::write(&mut discord.0, PING, &json!({ "beat": 1 })).await.unwrap();
        assert_eq!(wire::read(&mut discord.0).await.unwrap(), (PONG, json!({ "beat": 1 })));
        discord.event("VOICE_CHANNEL_SELECT", json!({ "channel_id": "7" })).await;
        discord.answer("GET_SELECTED_VOICE_CHANNEL", json!({ "id": "7", "name": "Lounge" })).await;
        assert_eq!(discord.answer("SET_VOICE_SETTINGS", json!({ "mute": true })).await["args"], json!({ "mute": true }));
        let refused = discord.hear().await;
        assert_eq!(refused["args"], json!({ "channel_id": null }));
        discord.say(json!({ "cmd": "SELECT_VOICE_CHANNEL", "evt": "ERROR", "nonce": refused["nonce"], "data": { "code": 1, "message": "No" } })).await;
        discord.event("VOICE_CHANNEL_SELECT", json!({ "channel_id": null })).await;
    });
    let link = DiscordLink::start(stream, "123", None, listener, &server).await.unwrap();
    assert_eq!(news.recv().await, Some(News::Permit("next".into())));
    assert_eq!(news.recv().await, Some(call("", false)));
    assert_eq!(news.recv().await, Some(call("Lounge", false)));
    assert_eq!(link.act(CallAction::Mute).await, Ok(()));
    assert_eq!(news.recv().await, Some(call("Lounge", true)));
    assert_eq!(link.act(CallAction::Leave).await, Err(CallError::Failed("No".into())));
    assert_eq!(news.recv().await, Some(News::Call(None)));
    script.await.unwrap();
    assert_eq!(news.recv().await, Some(News::Closed));
    assert_eq!(link.act(CallAction::Mute).await, Err(CallError::NotRunning));
    let form = request.await.unwrap();
    assert!(form.contains("code=c0de") && form.contains("code_verifier=") && form.contains("redirect_uri=http%3A%2F%2F127.0.0.1") && !form.contains("secret"), "{form}");
}

#[tokio::test]
async fn a_saved_permit_asks_nobody_and_is_replaced() {
    let (stream, mut discord, listener, mut news) = pair();
    let (server, request) = token_server("200 OK").await;
    let script = tokio::spawn(async move {
        discord.greet().await;
        discord.answer("AUTHENTICATE", json!({})).await;
        discord
    });
    let link = DiscordLink::start(stream, "123", Some("old".into()), listener, &server).await.unwrap();
    assert_eq!(news.recv().await, Some(News::Permit("next".into())));
    assert!(request.await.unwrap().contains("refresh_token=old"));
    drop(link);
    let _discord = script.await.unwrap();
    assert_eq!(news.recv().await, Some(News::Closed));
}

#[tokio::test]
async fn a_withdrawn_permit_is_not_a_failure_of_the_network() {
    let (stream, mut discord, listener, mut news) = pair();
    let (server, _request) = token_server("400 Bad Request").await;
    let script = tokio::spawn(async move { discord.greet().await });
    assert_eq!(DiscordLink::start(stream, "123", Some("old".into()), listener, &server).await.unwrap_err(), CallError::NotAllowed);
    script.await.unwrap();
    assert_eq!(news.recv().await, None);
}

#[tokio::test]
async fn an_unknown_application_is_told_apart() {
    let (stream, mut discord, listener, _news) = pair();
    let script = tokio::spawn(async move {
        discord.hear().await;
        wire::write(&mut discord.0, CLOSE, &json!({ "code": 4000, "message": "Invalid Client ID" })).await.unwrap();
        discord
    });
    assert_eq!(DiscordLink::start(stream, "123", None, listener, "http://127.0.0.1:9").await.unwrap_err(), CallError::UnknownApp);
    script.await.unwrap();
    let observer = Arc::new(Listener(mpsc::unbounded_channel().0));
    assert_eq!(DiscordLink::connect("12a", None, observer).await.unwrap_err(), CallError::UnknownApp);
}

#[tokio::test]
async fn a_giant_frame_is_refused() {
    let (mut ours, mut theirs) = duplex(64);
    theirs.write_all(&[1, 0, 0, 0, 255, 255, 255, 255]).await.unwrap();
    assert!(wire::read(&mut ours).await.is_err());
}
