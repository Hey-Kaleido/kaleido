//! Reads the chat of a Twitch channel as an anonymous visitor. It cannot write, and needs no account.
mod irc;

use futures_util::{SinkExt, StreamExt};
use irc::Line;
use kaleido_application::{ChatError, ChatObserver};
use kaleido_domain::{ChatLog, chat_channel};
use rustls::{ClientConfig, crypto::aws_lc_rs};
use rustls_platform_verifier::BuilderVerifierExt;
use std::{sync::Arc, time::Duration};
use tokio::{net::TcpStream, sync::oneshot, time::{Instant, sleep_until, timeout, timeout_at}};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async_tls_with_config, Connector, tungstenite::{Error, Message}};

const SERVER: &str = "wss://irc-ws.chat.twitch.tv:443";
/// The name every anonymous reader uses.
const VISITOR: &str = "justinfan27182";
const PATIENCE: Duration = Duration::from_secs(10);
/// The service says something at least every five minutes.
const SILENCE: Duration = Duration::from_secs(6 * 60);
/// A busy chat is redrawn this often at most.
const PACE: Duration = Duration::from_millis(300);

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// An open chat. Dropping it closes the connection.
#[derive(Debug)]
pub struct TwitchChat {
    _open: oneshot::Sender<()>,
}

impl TwitchChat {
    /// Joins `channel` and reports what is said from now on.
    pub async fn connect(channel: &str, observer: Arc<dyn ChatObserver>) -> Result<Self, ChatError> {
        Self::join(SERVER, channel, observer).await
    }

    async fn join(server: &str, channel: &str, observer: Arc<dyn ChatObserver>) -> Result<Self, ChatError> {
        let channel = chat_channel(channel).ok_or(ChatError::NoChannel)?;
        let deadline = Instant::now() + PATIENCE;
        let mut socket = timeout_at(deadline, greet(server, &channel)).await.map_err(|_| ChatError::Unreachable)??;
        // A channel that does not exist is never confirmed.
        timeout_at(deadline, confirm(&mut socket)).await.map_err(|_| ChatError::NoChannel)??;
        let (open, closed) = oneshot::channel();
        tokio::spawn(async move {
            follow(&mut socket, closed, observer.as_ref()).await;
            observer.chat_link_closed();
        });
        Ok(Self { _open: open })
    }
}

async fn greet(server: &str, channel: &str) -> Result<Socket, ChatError> {
    let (mut socket, _) = connect_async_tls_with_config(server, None, true, Some(encryption()?)).await.map_err(|_| ChatError::Unreachable)?;
    for line in ["CAP REQ :twitch.tv/tags twitch.tv/commands", &format!("NICK {VISITOR}"), &format!("JOIN #{channel}")] {
        say(&mut socket, line).await?;
    }
    Ok(socket)
}

/// Trusts what the operating system trusts.
fn encryption() -> Result<Connector, ChatError> {
    let builder = ClientConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider())).with_safe_default_protocol_versions();
    let config = builder.and_then(|builder| builder.with_platform_verifier()).map_err(|_| ChatError::Unreachable)?;
    Ok(Connector::Rustls(Arc::new(config.with_no_client_auth())))
}

async fn say(socket: &mut Socket, line: &str) -> Result<(), ChatError> {
    socket.send(Message::text(line)).await.map_err(|_| ChatError::Unreachable)
}

async fn confirm(socket: &mut Socket) -> Result<(), ChatError> {
    loop {
        let message = socket.next().await;
        if read(socket, message).await?.contains(&Line::Joined) {
            return Ok(());
        }
    }
}

/// Reads what arrived, after answering whatever the service needs answered.
async fn read(socket: &mut Socket, message: Option<Result<Message, Error>>) -> Result<Vec<Line>, ChatError> {
    let lines: Vec<_> = match message {
        Some(Ok(Message::Text(text))) => text.lines().filter_map(irc::read).collect(),
        Some(Ok(Message::Close(_)) | Err(_)) | None => return Err(ChatError::Unreachable),
        Some(Ok(_)) => Vec::new(),
    };
    for line in &lines {
        match line {
            Line::Ping(token) => say(socket, &format!("PONG :{token}")).await?,
            Line::Goodbye => return Err(ChatError::Unreachable),
            Line::Joined | Line::Event(_) => {}
        }
    }
    Ok(lines)
}

/// Reports changes until either side leaves.
async fn follow(socket: &mut Socket, mut closed: oneshot::Receiver<()>, observer: &dyn ChatObserver) {
    let mut log = ChatLog::default();
    let mut redraw: Option<Instant> = None;
    loop {
        tokio::select! {
            _ = &mut closed => break,
            () = sleep_until(redraw.unwrap_or_else(Instant::now)), if redraw.is_some() => {
                redraw = None;
                observer.chat_changed(log.messages());
            }
            message = timeout(SILENCE, socket.next()) => {
                let Ok(message) = message else { break };
                let Ok(lines) = read(socket, message).await else { break };
                for line in lines {
                    if let Line::Event(event) = line && log.apply(event) {
                        redraw.get_or_insert_with(|| Instant::now() + PACE);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
