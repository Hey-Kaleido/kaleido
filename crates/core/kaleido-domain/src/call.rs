//! Voice calls in chat apps.

/// What can be done in a call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallAction {
    /// Nobody hears the user.
    Mute,
    /// The others hear the user again.
    Unmute,
    /// The user hears nobody, and nobody hears the user.
    Deafen,
    /// The user hears again.
    Undeafen,
    /// Leave the call.
    Leave,
}

/// The call the user is in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Call {
    /// Identifies the channel.
    pub channel_id: String,
    /// Name of the channel; empty in private calls.
    pub channel: String,
    /// Whether nobody hears the user.
    pub is_muted: bool,
    /// Whether the user hears nobody.
    pub is_deafened: bool,
}

/// The identifier of a Discord application in what the user typed: it has only digits.
pub fn call_app_id(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}
