//! When an answer is said out loud, and which part of it.
use serde::{Deserialize, Serialize};

/// A piece for the voice, short so that it starts at once.
const LONGEST: usize = 260;
const MOST_SENTENCES: usize = 2;
/// An answer that nobody asked to hear whole stops here. Models are asked for less, so it seldom happens.
const LONGEST_ANSWER: usize = 700;

/// How answers sound. Off until the user turns it on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SpeechSettings {
    /// Whether answers may be said out loud.
    pub enabled: bool,
    /// Identifier of the system voice; empty picks one for the language of the answer.
    pub voice: String,
    /// Speed as a percentage of the voice's normal one.
    pub speed: u8,
}

impl Default for SpeechSettings {
    fn default() -> Self {
        Self { enabled: false, voice: String::new(), speed: 100 }
    }
}

/// What surrounds an answer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpeechMoment {
    /// Whether the question was spoken. Typed questions get silent answers.
    pub asked_by_voice: bool,
    /// Whether the user asked to hear all of it, which counts more than the settings.
    pub asked_aloud: bool,
    /// Whether an event is under way or the user is in a call.
    pub in_meeting: bool,
    /// Whether the computer is silenced.
    pub is_muted: bool,
}

/// What to say out loud, piece by piece; nothing when silence is better.
pub fn spoken(text: &str, settings: &SpeechSettings, moment: SpeechMoment) -> Vec<String> {
    let is_wanted = moment.asked_aloud || settings.enabled && moment.asked_by_voice;
    if !is_wanted || moment.in_meeting || moment.is_muted {
        return Vec::new();
    }
    let mut said = 0;
    let fits = |piece: &String| {
        let is_first = said == 0;
        said += piece.chars().count();
        is_first || moment.asked_aloud || said <= LONGEST_ANSWER
    };
    pieces(&plain(text)).into_iter().filter(|piece| !piece.is_empty()).take_while(fits).collect()
}

/// All of it in short pieces, so the voice starts at once.
fn pieces(text: &str) -> Vec<String> {
    let mut pieces: Vec<String> = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let piece = brief(rest);
        // A piece cut in the middle of a sentence ends with dots that the text does not have.
        let said = if rest.starts_with(&piece) { piece.as_str() } else { piece.trim_end_matches('…') };
        rest = rest[said.len()..].trim_start();
        // A laugh alone belongs to the sentence before it.
        match pieces.last_mut().filter(|_| REACTIONS.iter().any(|(_, sound)| *sound == said)) {
            Some(before) => *before = format!("{before} {said}"),
            None => pieces.push(said.to_owned()),
        }
    }
    pieces
}

/// A face that is heard as a laugh.
pub(crate) const LAUGH: &str = "😂";
/// A face that is heard as a sigh.
pub(crate) const SIGH: &str = "😮\u{200D}💨";
/// Sounds a voice may make, as they are written on screen and as a voice reads them.
const REACTIONS: [(&str, &str); 3] = [(LAUGH, "<laugh>"), ("🤣", "<laugh>"), (SIGH, "<sigh>")];

/// The same text for a voice that cannot laugh or sigh.
pub fn without_reactions(text: &str) -> String {
    let plain = REACTIONS.iter().fold(text.to_owned(), |text, (_, sound)| text.replace(sound, " "));
    plain.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Turns the faces that sound into sounds, once each, and drops the other ones: a voice would read their names.
fn with_sounds(line: &str) -> String {
    let sounds = REACTIONS.iter().fold(line.to_owned(), |text, (face, sound)| match text.split_once(face) {
        Some((before, after)) => format!("{before} {sound} {}", after.replace(face, "")),
        None => text,
    });
    sounds.chars().filter(|letter| !matches!(letter, '\u{1F000}'..='\u{1FAFF}' | '\u{2600}'..='\u{27BF}' | '\u{FE0F}' | '\u{200D}')).collect()
}

/// Removes Markdown, code and addresses, which make no sense when heard.
fn plain(text: &str) -> String {
    let mut lines = Vec::new();
    let mut in_code = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        let cells = crate::drawing::row(line.trim()).map(|cells| cells.join(", "));
        if cells.is_none() && line.trim().starts_with('|') {
            continue;
        }
        let line = cells.as_deref().unwrap_or(line).trim().trim_start_matches(['#', '>', '-', '*', '+', ' ']);
        if in_code || line.is_empty() {
            continue;
        }
        let line = with_sounds(&without_links(line));
        let words = line.split_whitespace().filter(|word| !word.contains("://")).collect::<Vec<_>>().join(" ");
        let mut words: String = words.chars().filter(|letter| !matches!(letter, '*' | '`')).collect();
        // Items of a list have no full stop, and the voice needs a pause.
        if !words.is_empty() && !words.ends_with(['>', '.', '!', '?', ':', ',', ';', '…']) {
            words.push('.');
        }
        lines.push(words);
    }
    lines.join(" ")
}

/// Keeps the text of `[text](address)`.
fn without_links(line: &str) -> String {
    let mut output = String::new();
    let mut rest = line;
    while let Some((before, after)) = rest.split_once('[') {
        let link = after.split_once("](").and_then(|(text, tail)| Some((text, tail.split_once(')')?.1)));
        output.push_str(before);
        match link {
            Some((text, tail)) => {
                output.push_str(text);
                rest = tail;
            }
            None => {
                output.push('[');
                rest = after;
            }
        }
    }
    output + rest
}

/// The first sentences, never cut inside a word.
fn brief(text: &str) -> String {
    let letters: Vec<(usize, char)> = text.char_indices().collect();
    let mut end = 0;
    let mut sentences = 0;
    for (count, (at, letter)) in letters.iter().enumerate() {
        let closes = matches!(letter, '.' | '!' | '?' | '…') && letters.get(count + 1).is_none_or(|(_, next)| next.is_whitespace());
        if closes && count < LONGEST {
            end = at + letter.len_utf8();
            sentences += 1;
        }
        if count >= LONGEST || sentences == MOST_SENTENCES {
            break;
        }
    }
    if end > 0 {
        return text[..end].trim().into();
    }
    match letters.get(LONGEST) {
        Some((limit, _)) => text[..*limit].rsplit_once(' ').map_or(&text[..*limit], |(head, _)| head).trim().to_owned() + "…",
        None => text.trim().into(),
    }
}
