//! The few lines of Twitch's chat protocol that matter here.
use kaleido_domain::{ChatEvent, ChatMessage};

/// A line that asks for something.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Line {
    /// The channel exists and its chat follows.
    Joined,
    /// Something happened in the chat.
    Event(ChatEvent),
    /// Must be answered with the same text.
    Ping(String),
    /// The server is about to close.
    Goodbye,
}

/// None for lines that carry nothing for us.
pub(crate) fn read(line: &str) -> Option<Line> {
    let (tags, line) = line.strip_prefix('@').map_or(Some(("", line)), |rest| rest.split_once(' '))?;
    let (source, line) = line.strip_prefix(':').map_or(Some(("", line)), |rest| rest.split_once(' '))?;
    let (head, text) = line.split_once(" :").map_or((line, None), |(head, text)| (head, Some(text)));
    let tag = |name: &str| tags.split(';').find_map(|pair| pair.split_once('=').filter(|(key, _)| *key == name)).map(|(_, value)| value);
    let event = match head.split(' ').next()? {
        "PING" => return Some(Line::Ping(text.unwrap_or_default().into())),
        "RECONNECT" => return Some(Line::Goodbye),
        "ROOMSTATE" => return Some(Line::Joined),
        "PRIVMSG" => {
            let login = source.split('!').next()?;
            let color = tag("color").and_then(|color| u32::from_str_radix(color.strip_prefix('#')?, 16).ok());
            // "/me" wraps its text.
            let text = text?.trim_start_matches("\u{1}ACTION ");
            ChatEvent::Said(ChatMessage::new(tag("id")?, login, &unescaped(tag("display-name").unwrap_or_default()), color, text)?)
        }
        "CLEARMSG" => ChatEvent::Removed { id: tag("target-msg-id")?.into() },
        "CLEARCHAT" => text.map_or(ChatEvent::Cleared, |login| ChatEvent::Silenced { login: login.into() }),
        _ => return None,
    };
    Some(Line::Event(event))
}

fn unescaped(value: &str) -> String {
    value.replace("\\s", " ").replace("\\:", ";").replace("\\\\", "\\")
}
