//! Requests about the desktop, the quick controls and the weather, in every language at once.
use super::lexicon::lexicon;
use super::tools::{after, trim};
use super::{Token, joined};
use crate::Command;

pub(super) fn interpret(tokens: &[Token]) -> Option<Command> {
    let say = &lexicon().requests;
    let shown = after(tokens, &say.open).or_else(|| after(tokens, &say.want)).unwrap_or_else(|| tokens.to_vec());
    let shown = joined(&trim(shown));
    if say.controls.has(&shown) {
        return Some(Command::ShowControls);
    }
    if say.weather.has(&shown) {
        return Some(Command::ShowWeather);
    }
    if tokens.len() > 9 || after(tokens, &say.search).is_some() || after(tokens, &say.mentions).is_some() {
        return None;
    }
    let text = joined(tokens);
    if say.widget.within(&text) {
        let on = after(tokens, &say.remove).or_else(|| after(tokens, &say.quit)).is_none();
        return Some(lexicon().widgets.within(&text).map_or(Command::ShowDesktop, |kind| Command::SetWidget { kind, on }));
    }
    say.wallpaper.within(&text).then_some(Command::ShowDesktop)
}
