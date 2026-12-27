//! Conversations with an invented OBS.
use super::{ObsLink, session::proof};
use futures_util::{SinkExt, StreamExt};
use kaleido_application::{StudioError, StudioLink, StudioObserver};
use kaleido_domain::{Studio, StudioAction};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use tokio::{net::{TcpListener, TcpStream}, sync::mpsc, time::{Duration, timeout}};
use tokio_tungstenite::{WebSocketStream, accept_async, tungstenite::{Message, protocol::CloseFrame}};

const PASSWORD: &str = "secret";

struct Obs(WebSocketStream<TcpStream>);

impl Obs {
    async fn say(&mut self, operation: u64, data: Value) {
        self.0.send(Message::text(json!({ "op": operation, "d": data }).to_string())).await.unwrap();
    }

    async fn hear(&mut self) -> Option<Value> {
        loop {
            match self.0.next().await?.ok()? {
                Message::Text(text) => return serde_json::from_str(&text).ok(),
                Message::Close(_) => return None,
                _ => {}
            }
        }
    }

    async fn state(&mut self, event: &str, active: bool) {
        self.say(5, json!({ "eventType": event, "eventIntent": 64, "eventData": { "outputActive": active } })).await;
    }
}

/// Accepts one connection, checks who it is and answers until it leaves.
async fn run(listener: TcpListener) {
    let (stream, _) = listener.accept().await.unwrap();
    let mut obs = Obs(accept_async(stream).await.unwrap());
    obs.say(0, json!({ "rpcVersion": 1, "authentication": { "challenge": "c", "salt": "s" } })).await;
    let Some(identity) = obs.hear().await else { return };
    assert_eq!(identity["d"]["eventSubscriptions"], 64);
    assert!(!identity.to_string().contains(PASSWORD));
    if identity["d"]["authentication"] != proof(PASSWORD, "s", "c") {
        obs.0.close(Some(CloseFrame { code: 4009.into(), reason: "".into() })).await.unwrap();
        return;
    }
    obs.say(2, json!({ "negotiatedRpcVersion": 1 })).await;
    while let Some(request) = obs.hear().await {
        let (id, name) = (request["d"]["requestId"].clone(), request["d"]["requestType"].as_str().unwrap().to_owned());
        let (status, data) = match name.as_str() {
            "GetRecordStatus" => (json!({ "result": true, "code": 100 }), json!({ "outputActive": true })),
            "StartStream" => (json!({ "result": false, "code": 703, "comment": "No server" }), Value::Null),
            _ => (json!({ "result": true, "code": 100 }), json!({ "outputActive": false })),
        };
        obs.say(7, json!({ "requestType": name, "requestId": id, "requestStatus": status, "responseData": data })).await;
        if name == "StopRecord" {
            obs.0.send(Message::Ping(Vec::new().into())).await.unwrap();
            obs.state("RecordStateChanged", false).await;
            obs.state("RecordStateChanged", false).await;
            obs.state("StreamStateChanged", true).await;
        }
    }
}

struct Notes(Mutex<mpsc::UnboundedSender<Option<Studio>>>);

impl StudioObserver for Notes {
    fn studio_changed(&self, studio: Studio) {
        let _ = self.0.lock().unwrap().send(Some(studio));
    }
    fn studio_link_closed(&self) {
        let _ = self.0.lock().unwrap().send(None);
    }
}

async fn connect(password: Option<&str>) -> (Result<ObsLink, StudioError>, mpsc::UnboundedReceiver<Option<Studio>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(run(listener));
    let (sender, news) = mpsc::unbounded_channel();
    (ObsLink::connect(port, password, Arc::new(Notes(Mutex::new(sender)))).await, news)
}

async fn next(news: &mut mpsc::UnboundedReceiver<Option<Studio>>) -> Option<Studio> {
    timeout(Duration::from_secs(5), news.recv()).await.unwrap().unwrap()
}

#[tokio::test]
async fn follows_and_controls_obs() {
    let (link, mut news) = connect(Some(PASSWORD)).await;
    let link = link.unwrap();
    assert_eq!(next(&mut news).await, Some(Studio { is_recording: true, is_live: false }));
    assert_eq!(link.act(StudioAction::StopRecording).await, Ok(()));
    // The repeated event is not news.
    assert_eq!(next(&mut news).await, Some(Studio::default()));
    assert_eq!(next(&mut news).await, Some(Studio { is_recording: false, is_live: true }));
    assert_eq!(link.act(StudioAction::StartStream).await, Err(StudioError::Failed("No server".into())));
    drop(link);
    assert_eq!(next(&mut news).await, None);
}

#[tokio::test]
async fn a_wrong_password_is_explained() {
    for password in [None, Some(""), Some("other")] {
        assert_eq!(connect(password).await.0.unwrap_err(), StudioError::WrongPassword, "{password:?}");
    }
}

#[tokio::test]
async fn a_closed_obs_is_normal() {
    let port = TcpListener::bind("127.0.0.1:0").await.unwrap().local_addr().unwrap().port();
    let (sender, _news) = mpsc::unbounded_channel();
    assert_eq!(ObsLink::connect(port, None, Arc::new(Notes(Mutex::new(sender)))).await.unwrap_err(), StudioError::NotRunning);
}
