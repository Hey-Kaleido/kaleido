//! Requests about parts of the island and about one app's sound, in every language at once.
use super::lexicon::{Phrases, lexicon};
use super::tools::{VOLUME_STEP, after, trim};
use super::{Token, joined, written};
use crate::{Command, VolumeChange};

/// `input` is the whole sentence; tokens have lost their percent signs.
pub(super) fn interpret(tokens: &[Token], input: &str) -> Option<Command> {
    let say = &lexicon().requests;
    let text = joined(tokens);
    let is = |phrases: &Phrases, rest: Vec<Token>| phrases.has(&joined(&trim(rest)));
    let shown = after(tokens, &say.open).or_else(|| after(tokens, &say.want)).unwrap_or_else(|| tokens.to_vec());
    if is(&say.mixer, shown.clone()) {
        return Some(Command::ShowMixer);
    }
    if is(&say.chat, shown) {
        return Some(Command::ShowChat { on: true });
    }
    if after(tokens, &say.hide).or_else(|| after(tokens, &say.quit)).is_some_and(|rest| is(&say.chat, rest)) {
        return Some(Command::ShowChat { on: false });
    }
    if tokens.len() <= 7 && say.theme.within(&text) && let Some(theme) = lexicon().themes.within(&text) {
        return Some(Command::SetTheme { theme });
    }
    let (name, change) = app_volume(tokens, input)?;
    let name = trim(name);
    let is_app = !name.is_empty() && name.len() <= 4 && !name.iter().any(|token| say.generic_sound.has(&token.norm) || say.microphone.has(&token.norm));
    is_app.then(|| Command::SetAppVolume { name: written(&name), change })
}

fn app_volume(tokens: &[Token], input: &str) -> Option<(Vec<Token>, VolumeChange)> {
    let say = &lexicon().requests;
    let (rest, level) = level(tokens);
    let says = |words: &Phrases| tokens.iter().any(|token| words.has(&token.norm));
    let up_or_down = || {
        if says(&say.up) { Some(VOLUME_STEP) } else { says(&say.down).then_some(-VOLUME_STEP) }.map(|points| VolumeChange::Move { points })
    };
    let named = (0..rest.len()).find_map(|start| after(&rest[start..], &say.of_volume));
    if let Some(name) = named && let Some(change) = level.map(|percent| VolumeChange::Set { percent }).or_else(up_or_down) {
        return Some((name, change));
    }
    for (phrases, points) in [(&say.softer, -VOLUME_STEP), (&say.louder, VOLUME_STEP)] {
        if let Some(name) = after(&rest, phrases) {
            return Some((name, level.map_or(VolumeChange::Move { points }, |percent| VolumeChange::Set { percent })));
        }
    }
    if let (Some(name), Some(percent)) = (after(&rest, &say.r#move), level) {
        return Some((name, VolumeChange::Set { percent }));
    }
    if let Some(name) = after(tokens, &say.unmute) {
        return Some((name, VolumeChange::Set { percent: 100 }));
    }
    if let Some(name) = after(tokens, &say.mute) {
        return Some((name, VolumeChange::Set { percent: 0 }));
    }
    let mut name = after(&rest, &say.put)?;
    if let Some(percent) = level {
        // Without a percent sign the number could be anything.
        let is_percent = input.contains('%') || say.percent.within(&joined(tokens));
        return is_percent.then_some((name, VolumeChange::Set { percent }));
    }
    let last = name.pop()?.norm;
    let points = if say.put_up.has(&last) { VOLUME_STEP } else { say.put_down.has(&last).then_some(-VOLUME_STEP)? };
    Some((name, VolumeChange::Move { points }))
}

/// Takes a level such as "al 30%" or "to 30 percent" off the end.
fn level(tokens: &[Token]) -> (Vec<Token>, Option<u8>) {
    let say = &lexicon().requests;
    let words: Vec<_> = tokens.iter().map(|token| token.norm.as_str()).collect();
    let sign = say.percent.iter().map(|phrase| phrase.split(' ').collect::<Vec<_>>()).find(|phrase| words.ends_with(phrase));
    let end = words.len() - sign.map_or(0, |phrase| phrase.len());
    let Some(percent) = end.checked_sub(1).and_then(|last| words[last].parse::<u32>().ok()) else {
        return (tokens.to_vec(), None);
    };
    let has_link = end >= 2 && say.level_link.has(words[end - 2]);
    (tokens[..end - if has_link { 2 } else { 1 }].to_vec(), Some(percent.min(100) as u8))
}
