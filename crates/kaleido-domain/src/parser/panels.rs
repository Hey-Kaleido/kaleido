//! Requests about parts of the island and about one app's sound, in both languages.
use super::tools::{DOWN, GENERIC_SOUND, MICROPHONE, MUTE, OPEN, QUIT, UNMUTE, UP, VOLUME_STEP, WANT, after, joined, trim};
use super::{Token, contains_phrase};
use crate::{Command, Theme, VolumeChange};

const MIXER: &[&str] = &[
    "mezclador", "mezclador de volumen", "mezclador de sonido", "volumen de las apps", "volumen de las aplicaciones", "volumen de cada app", "volumen por app",
    "volume mixer", "mixer", "sound mixer", "app volumes", "volume of my apps", "volume of each app",
];
const CHAT: &[&str] = &[
    "chat de twitch", "chat del stream", "chat del directo", "chat de mi directo", "chat de mi stream", "chat de mi canal", "twitch chat", "stream chat",
    "my stream chat", "my twitch chat", "chat of my stream",
];
const HIDE: &[&str] = &["oculta", "esconde", "quita", "hide"];
const PUT: &[&str] = &["pon", "ponme", "ponle", "deja", "set", "put", "turn"];
const SOFTER: &[&str] = &["bajale a", "bajale el volumen a", "turn down", "lower"];
const LOUDER: &[&str] = &["subele a", "subele el volumen a", "turn up", "raise"];
/// Too vague alone: these need a level.
const MOVE: &[&str] = &["baja a", "baja", "sube a", "sube", "bring"];
const OF_VOLUME: &[&str] = &["volumen de", "volumen del", "volumen a", "volume of", "volume for"];
const THEMES: &[(&str, Theme)] = &[
    ("negro", Theme::Black), ("black", Theme::Black), ("grafito", Theme::Graphite), ("graphite", Theme::Graphite), ("atardecer", Theme::Dusk),
    ("dusk", Theme::Dusk), ("oceano", Theme::Ocean), ("ocean", Theme::Ocean), ("bosque", Theme::Forest), ("forest", Theme::Forest),
    ("orquidea", Theme::Orchid), ("orchid", Theme::Orchid),
];

/// `input` is the whole sentence; tokens have lost their percent signs.
pub(super) fn interpret(tokens: &[Token], input: &str) -> Option<Command> {
    let text = joined(tokens);
    let is = |phrases: &[&str], rest: Vec<Token>| phrases.contains(&joined(&trim(rest)).as_str());
    let shown = after(tokens, OPEN).or_else(|| after(tokens, WANT)).unwrap_or_else(|| tokens.to_vec());
    if is(MIXER, shown.clone()) {
        return Some(Command::ShowMixer);
    }
    if is(CHAT, shown) {
        return Some(Command::ShowChat { on: true });
    }
    if after(tokens, HIDE).or_else(|| after(tokens, QUIT)).is_some_and(|rest| is(CHAT, rest)) {
        return Some(Command::ShowChat { on: false });
    }
    if tokens.len() <= 7 && ["tema", "theme"].iter().any(|word| contains_phrase(&text, word)) {
        let named = THEMES.iter().find(|(name, _)| contains_phrase(&text, name));
        if let Some((_, theme)) = named {
            return Some(Command::SetTheme { theme: *theme });
        }
    }
    let (name, change) = app_volume(tokens, input)?;
    let name = trim(name);
    let is_app = !name.is_empty() && name.len() <= 4 && !name.iter().any(|token| [GENERIC_SOUND, MICROPHONE].concat().contains(&token.norm.as_str()));
    is_app.then(|| Command::SetAppVolume { name: name.iter().map(|token| token.raw.as_str()).collect::<Vec<_>>().join(" "), change })
}

fn app_volume(tokens: &[Token], input: &str) -> Option<(Vec<Token>, VolumeChange)> {
    let (rest, level) = level(tokens);
    let says = |words: &[&str]| tokens.iter().any(|token| words.contains(&token.norm.as_str()));
    let up_or_down = || {
        if says(UP) { Some(VOLUME_STEP) } else { says(DOWN).then_some(-VOLUME_STEP) }.map(|points| VolumeChange::Move { points })
    };
    if let Some(start) = (0..rest.len()).find(|start| after(&rest[*start..], OF_VOLUME).is_some()) {
        let change = level.map(|percent| VolumeChange::Set { percent }).or_else(up_or_down)?;
        return Some((after(&rest[start..], OF_VOLUME)?, change));
    }
    for (phrases, points) in [(SOFTER, -VOLUME_STEP), (LOUDER, VOLUME_STEP)] {
        if let Some(name) = after(&rest, phrases) {
            return Some((name, level.map_or(VolumeChange::Move { points }, |percent| VolumeChange::Set { percent })));
        }
    }
    if let (Some(name), Some(percent)) = (after(&rest, MOVE), level) {
        return Some((name, VolumeChange::Set { percent }));
    }
    if let Some(name) = after(tokens, UNMUTE) {
        return Some((name, VolumeChange::Set { percent: 100 }));
    }
    if let Some(name) = after(tokens, MUTE) {
        return Some((name, VolumeChange::Set { percent: 0 }));
    }
    let mut name = after(&rest, PUT)?;
    if let Some(percent) = level {
        // Without a percent sign the number could be anything.
        let is_percent = ["%", "por ciento", "percent"].iter().any(|sign| input.to_lowercase().contains(sign));
        return is_percent.then_some((name, VolumeChange::Set { percent }));
    }
    let points = match name.pop()?.norm.as_str() {
        "down" => -VOLUME_STEP,
        "up" => VOLUME_STEP,
        _ => return None,
    };
    Some((name, VolumeChange::Move { points }))
}

/// Takes a level such as "al 30%" or "to 30 percent" off the end.
fn level(tokens: &[Token]) -> (Vec<Token>, Option<u8>) {
    let words: Vec<_> = tokens.iter().map(|token| token.norm.as_str()).collect();
    let end = match words.as_slice() {
        [.., "por", "ciento"] => words.len() - 2,
        [.., "percent"] => words.len() - 1,
        _ => words.len(),
    };
    let Some(percent) = end.checked_sub(1).and_then(|last| words[last].parse::<u32>().ok()) else {
        return (tokens.to_vec(), None);
    };
    let has_link = end >= 2 && ["al", "a", "en", "to", "at"].contains(&words[end - 2]);
    (tokens[..end - if has_link { 2 } else { 1 }].to_vec(), Some(percent.min(100) as u8))
}
