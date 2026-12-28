//! Chat of a live stream, as read by whoever streams.
use std::collections::VecDeque;

const LONGEST_TEXT: usize = 500;
/// Colors for people who have not chosen one: the brand's own.
const COLORS: [u32; 5] = [0xFF5B2E, 0x4CB4FF, 0xFFC21A, 0xFFA9D6, 0x35D07F];
const DARKEST: f64 = 0.22;

/// Something a viewer wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatMessage {
    /// Identifier given by the service.
    pub id: String,
    /// Account name, used by moderators.
    pub login: String,
    /// Name on screen.
    pub author: String,
    /// Color of the name, as 0xRRGGBB. Always legible on black.
    pub color: u32,
    /// What they wrote.
    pub text: String,
}

impl ChatMessage {
    /// Cleans what the service sent; none when nothing is left to read.
    pub fn new(id: &str, login: &str, author: &str, color: Option<u32>, text: &str) -> Option<Self> {
        let clean = |text: &str| text.chars().filter(|letter| !letter.is_control()).take(LONGEST_TEXT).collect::<String>().trim().to_owned();
        let (text, author) = (clean(text), clean(author));
        let own = COLORS[login.bytes().map(usize::from).sum::<usize>() % COLORS.len()];
        (!text.is_empty() && !login.is_empty()).then(|| Self {
            id: id.into(),
            login: login.into(),
            author: if author.is_empty() { login.into() } else { author },
            color: color.map_or(own, legible),
            text,
        })
    }
}

/// What happens in a chat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatEvent {
    /// Someone wrote.
    Said(ChatMessage),
    /// A moderator removed one message.
    Removed {
        /// Identifier of the message.
        id: String,
    },
    /// A moderator removed everything one person wrote.
    Silenced {
        /// Account name.
        login: String,
    },
    /// A moderator emptied the chat.
    Cleared,
}

/// The last messages, oldest first. What moderators remove disappears here too.
#[derive(Debug, Clone, Default)]
pub struct ChatLog {
    messages: VecDeque<ChatMessage>,
}

impl ChatLog {
    /// Most messages kept.
    pub const LIMIT: usize = 60;

    /// Applies an event. Returns true when the chat looks different.
    pub fn apply(&mut self, event: ChatEvent) -> bool {
        let before = self.messages.len();
        match event {
            ChatEvent::Said(message) => {
                self.messages.push_back(message);
                if self.messages.len() > Self::LIMIT {
                    self.messages.pop_front();
                }
                return true;
            }
            ChatEvent::Removed { id } => self.messages.retain(|message| message.id != id),
            ChatEvent::Silenced { login } => self.messages.retain(|message| message.login != login),
            ChatEvent::Cleared => self.messages.clear(),
        }
        self.messages.len() != before
    }

    /// Everything kept.
    pub fn messages(&self) -> Vec<ChatMessage> {
        self.messages.iter().cloned().collect()
    }
}

/// Reads a channel written as a name, a mention or a link; none when it cannot be one.
pub fn chat_channel(text: &str) -> Option<String> {
    let text = text.trim().to_lowercase();
    let text = text.strip_prefix("https://").unwrap_or(&text);
    let text = text.strip_prefix("www.").unwrap_or(text);
    let name = text.strip_prefix("twitch.tv/").unwrap_or(text).trim_start_matches(['@', '#']).trim_end_matches('/');
    let is_name = (3..=25).contains(&name.len()) && name.bytes().all(|letter| letter.is_ascii_alphanumeric() || letter == b'_');
    is_name.then(|| name.to_owned())
}

/// Lightens a color until it can be read on black.
fn legible(color: u32) -> u32 {
    let mut parts = [16, 8, 0].map(|shift| f64::from(color >> shift & 0xFF));
    while luminance(parts) < DARKEST {
        parts = parts.map(|part| part + (255.0 - part) * 0.1);
    }
    parts.iter().fold(0, |color, part| color << 8 | part.round() as u32)
}

fn luminance(parts: [f64; 3]) -> f64 {
    let [red, green, blue] = parts.map(|part| (part / 255.0).powf(2.2));
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}
