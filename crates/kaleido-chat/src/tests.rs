//! Conversations with an invented Twitch.
use super::{TwitchChat, irc::{Line, read}};
use futures_util::{SinkExt, StreamExt};
use kaleido_application::{ChatError, ChatObserver};
use kaleido_domain::{ChatEvent, ChatMessage};
use std::{sync::{Arc, Mutex}, time::Duration};
use tokio::{net::TcpListener, sync::mpsc, task::JoinHandle, time::timeout};
use tokio_tungstenite::{accept_async, tungstenite::Message};

const HELLO: &str = "@color=#FFA9D6;display-name=Ana;id=m1 :ana!ana@ana.tmi.twitch.tv PRIVMSG #some_one :hola :) a todos";

struct Notes(Mutex<mpsc::UnboundedSender<Option<Vec<ChatMessage>>>>);

impl ChatObserver for Notes {
    fn chat_changed(&self, messages: Vec<ChatMessage>) {
        let _ = self.0.lock().unwrap().send(Some(messages));
    }
    fn chat_link_closed(&self) {
        let _ = self.0.lock().unwrap().send(None);
    }
}

/// Greets, sends `script` and returns everything the visitor said until it left.
async fn serve(script: &'static [&'static str]) -> (String, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("ws://{}", listener.local_addr().unwrap());
    let heard = tokio::spawn(async move {
        let mut socket = accept_async(listener.accept().await.unwrap().0).await.unwrap();
        let mut heard = Vec::new();
        while let Some(Ok(message)) = socket.next().await {
            let Message::Text(text) = message else { continue };
            heard.push(text.to_string());
            if text.starts_with("JOIN") {
                for lines in script {
                    socket.send(Message::text(*lines)).await.unwrap();
                }
            }
        }
        heard
    });
    (address, heard)
}

async fn next(news: &mut mpsc::UnboundedReceiver<Option<Vec<ChatMessage>>>) -> Option<Vec<ChatMessage>> {
    timeout(Duration::from_secs(5), news.recv()).await.unwrap().unwrap()
}

#[tokio::test]
async fn reads_without_an_account_and_never_writes_in_the_chat() {
    let (server, heard) = serve(&[
        "@room-id=1 :tmi.twitch.tv ROOMSTATE #some_one\r\n", "PING :tmi.twitch.tv\r\n",
        "@id=m0 :troll!troll@x PRIVMSG #some_one :spam\r\n@ban-duration=1 :tmi.twitch.tv CLEARCHAT #some_one :troll\r\n", HELLO,
    ]).await;
    let (sender, mut news) = mpsc::unbounded_channel();
    let chat = TwitchChat::join(&server, "https://twitch.tv/Some_One", Arc::new(Notes(Mutex::new(sender)))).await.unwrap();
    let messages = next(&mut news).await.unwrap();
    assert_eq!(messages.iter().map(|message| (message.author.as_str(), message.text.as_str())).collect::<Vec<_>>(), [("Ana", "hola :) a todos")]);
    drop(chat);
    assert_eq!(next(&mut news).await, None);
    let heard = heard.await.unwrap();
    assert_eq!(heard[2..], ["JOIN #some_one", "PONG :tmi.twitch.tv"]);
    assert!(!heard.iter().any(|line| line.starts_with("PASS") || line.starts_with("PRIVMSG")));
}

#[tokio::test]
async fn a_name_that_cannot_be_a_channel_is_never_sent() {
    let (sender, _news) = mpsc::unbounded_channel();
    let result = TwitchChat::join("ws://127.0.0.1:1", "a b\r\nJOIN #c", Arc::new(Notes(Mutex::new(sender)))).await;
    assert_eq!(result.unwrap_err(), ChatError::NoChannel);
}

#[test]
fn lines_are_understood() {
    assert_eq!(read(":tmi.twitch.tv RECONNECT"), Some(Line::Goodbye));
    assert_eq!(read(":tmi.twitch.tv CLEARCHAT #some_one"), Some(Line::Event(ChatEvent::Cleared)));
    assert_eq!(read("@login=ana;target-msg-id=m1 :tmi.twitch.tv CLEARMSG #some_one :x"), Some(Line::Event(ChatEvent::Removed { id: "m1".into() })));
    let Some(Line::Event(ChatEvent::Said(message))) = read("@id=2;display-name=A\\sB;color= :ab!ab@x PRIVMSG #c :\u{1}ACTION waves\u{1}") else { panic!() };
    assert_eq!((message.author.as_str(), message.text.as_str()), ("A B", "waves"));
    for line in ["", "@", ":x", "@id=1 :a!a@x PRIVMSG #c", ":tmi.twitch.tv 001 visitor :Welcome"] {
        assert_eq!(read(line), None, "{line}");
    }
}
