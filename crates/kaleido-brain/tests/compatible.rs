//! The compatible adapter against a real local socket.
use kaleido_application::{Brain, BrainError};
use kaleido_brain::Brains;
use kaleido_domain::{BrainProvider, BrainSettings, Prompt, Turn};
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::TcpListener, task::JoinHandle};

async fn serve(status: &'static str, extra: &'static str, body: &'static str) -> (BrainSettings, JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}/v1/", listener.local_addr().unwrap());
    let seen = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut request = Vec::new();
        let mut chunk = [0; 4096];
        loop {
            let count = stream.read(&mut chunk).await.unwrap();
            request.extend_from_slice(&chunk[..count]);
            let text = String::from_utf8_lossy(&request).to_lowercase();
            let Some((head, sent)) = text.split_once("\r\n\r\n") else { continue };
            let length = head.lines().find_map(|line| line.strip_prefix("content-length: ")).map_or(0, |value| value.parse().unwrap());
            if sent.len() >= length {
                break;
            }
        }
        let reply = format!("HTTP/1.1 {status}\r\n{extra}content-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
        stream.write_all(reply.as_bytes()).await.unwrap();
        String::from_utf8(request).unwrap()
    });
    let settings = BrainSettings { provider: BrainProvider::Compatible, address, compatible_model: "tiny".into(), ..Default::default() };
    (settings, seen)
}

fn prompt(settings: BrainSettings) -> Prompt {
    let turns = vec![Turn { question: "before".into(), answer: "yes".into() }];
    Prompt { settings, instructions: "rules".into(), turns, question: "now".into() }
}

#[tokio::test]
async fn a_question_reaches_only_the_chosen_server() {
    let (settings, seen) = serve("200 OK", "", r#"{"choices":[{"message":{"role":"assistant","content":"Hi"}}]}"#).await;
    assert_eq!(Brains.complete(&prompt(settings), "secret").await.unwrap(), "Hi");
    let request = seen.await.unwrap();
    assert!(request.starts_with("POST /v1/chat/completions "));
    assert!(request.contains("Bearer secret"));
    assert!(request.ends_with(
        r#"{"model":"tiny","messages":[{"role":"system","content":"rules"},{"role":"user","content":"before"},{"role":"assistant","content":"yes"},{"role":"user","content":"now"}]}"#
    ));
}

#[tokio::test]
async fn a_local_server_needs_no_key() {
    let (settings, seen) = serve("200 OK", "", r#"{"data":[{"id":"tiny"}]}"#).await;
    assert_eq!(Brains.models(&settings, "").await.unwrap(), ["tiny"]);
    assert!(!seen.await.unwrap().to_lowercase().contains("authorization"));
}

#[tokio::test]
async fn redirects_are_not_followed() {
    let (settings, _seen) = serve("307 Temporary Redirect", "location: https://example.com/\r\n", "").await;
    assert!(matches!(Brains.models(&settings, "secret").await, Err(BrainError::Failed(_))));
}

#[tokio::test]
async fn errors_are_told_apart() {
    for (status, expected) in [("401 Unauthorized", BrainError::BadKey), ("429 Too Many Requests", BrainError::LimitReached), ("404 Not Found", BrainError::NotFound)] {
        let (settings, _seen) = serve(status, "", "{}").await;
        assert_eq!(Brains.models(&settings, "secret").await, Err(expected));
    }
}

#[tokio::test]
async fn nothing_is_sent_without_a_provider_a_key_or_a_safe_address() {
    let off = BrainSettings::default();
    let claude = BrainSettings { provider: BrainProvider::Claude, ..Default::default() };
    let plain = BrainSettings { provider: BrainProvider::Compatible, address: "http://api.openai.com/v1".into(), ..Default::default() };
    assert_eq!(Brains.models(&off, "secret").await, Err(BrainError::NotReady));
    assert_eq!(Brains.models(&claude, "").await, Err(BrainError::NotReady));
    assert_eq!(Brains.models(&plain, "secret").await, Err(BrainError::NotReady));
}
