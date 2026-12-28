//! The chat of a live stream exposed to the native apps.
use kaleido_application::{ChatError, ChatObserver};
use kaleido_chat::TwitchChat;
use kaleido_domain::ChatMessage;
use std::sync::Arc;

/// Why a chat could not be read.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum ChatFailure {
    /// No channel has that name.
    #[error("no channel")]
    NoChannel,
    /// The service did not answer.
    #[error("unreachable")]
    Unreachable,
}

impl From<ChatError> for ChatFailure {
    fn from(error: ChatError) -> Self {
        match error {
            ChatError::NoChannel => Self::NoChannel,
            ChatError::Unreachable => Self::Unreachable,
        }
    }
}

/// Learns what a chat says. Called from background threads.
#[uniffi::export(foreign)]
pub trait ChatListener: Send + Sync {
    /// The chat looks different. Carries everything kept, oldest first.
    fn chat_changed(&self, messages: Vec<ChatMessage>);
    /// The connection ended.
    fn chat_link_closed(&self);
}

struct Relay(Arc<dyn ChatListener>);

impl ChatObserver for Relay {
    fn chat_changed(&self, messages: Vec<ChatMessage>) {
        self.0.chat_changed(messages);
    }
    fn chat_link_closed(&self) {
        self.0.chat_link_closed();
    }
}

/// An open chat. Dropping it closes the connection.
#[derive(uniffi::Object)]
pub struct StreamChat {
    _link: TwitchChat,
}

/// Reads the chat of a Twitch channel, without an account and without writing.
#[uniffi::export(async_runtime = "tokio")]
pub async fn read_twitch_chat(channel: String, listener: Arc<dyn ChatListener>) -> Result<Arc<StreamChat>, ChatFailure> {
    Ok(Arc::new(StreamChat { _link: TwitchChat::connect(&channel, Arc::new(Relay(listener))).await? }))
}

/// Reads a channel written as a name, a mention or a link; none when it cannot be one.
#[uniffi::export]
pub fn chat_channel(text: String) -> Option<String> {
    kaleido_domain::chat_channel(&text)
}
