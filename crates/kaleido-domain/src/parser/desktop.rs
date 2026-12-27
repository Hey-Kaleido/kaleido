//! Requests about the desktop and the quick controls, in both languages.
use super::tools::{OPEN, QUIT, SEARCH, WANT, after, joined, trim};
use super::{Token, contains_phrase};
use crate::{Command, WidgetKind};

const CONTROLS: &[&str] = &[
    "controles", "controles rapidos", "centro de control", "mis controles", "controls", "quick controls", "control center", "my controls",
];
const WALLPAPER: &[&str] = &["fondo de pantalla", "fondos de pantalla", "fondo de escritorio", "fondo del escritorio", "wallpaper", "wallpapers", "desktop background"];
const WIDGET: &[&str] = &["widget", "widgets"];
const REMOVE: &[&str] = &["quita", "quitar", "quitame", "oculta", "esconde", "elimina", "borra", "remove", "hide", "delete", "take away"];
/// Sentences about something else that may mention these words.
const OTHER: &[&str] = &["anota", "apunta", "nota", "recuerdame", "agenda", "remind me", "note", "schedule", "write", "escribe"];
const KINDS: &[(&str, WidgetKind)] = &[
    ("reloj", WidgetKind::Clock), ("hora", WidgetKind::Clock), ("clock", WidgetKind::Clock), ("time", WidgetKind::Clock), ("dia", WidgetKind::Day),
    ("calendario", WidgetKind::Day), ("recordatorios", WidgetKind::Day), ("day", WidgetKind::Day), ("calendar", WidgetKind::Day),
    ("reminders", WidgetKind::Day), ("musica", WidgetKind::Music), ("music", WidgetKind::Music), ("temporizador", WidgetKind::Focus),
    ("enfoque", WidgetKind::Focus), ("timer", WidgetKind::Focus), ("focus", WidgetKind::Focus), ("procesador", WidgetKind::Load),
    ("memoria", WidgetKind::Load), ("rendimiento", WidgetKind::Load), ("processor", WidgetKind::Load), ("memory", WidgetKind::Load),
    ("performance", WidgetKind::Load), ("semana", WidgetKind::Week), ("week", WidgetKind::Week),
];

pub(super) fn interpret(tokens: &[Token]) -> Option<Command> {
    let shown = after(tokens, OPEN).or_else(|| after(tokens, WANT)).unwrap_or_else(|| tokens.to_vec());
    if CONTROLS.contains(&joined(&trim(shown)).as_str()) {
        return Some(Command::ShowControls);
    }
    if tokens.len() > 9 || after(tokens, SEARCH).is_some() || after(tokens, OTHER).is_some() {
        return None;
    }
    let text = joined(tokens);
    let has = |phrases: &[&str]| phrases.iter().any(|phrase| contains_phrase(&text, phrase));
    if has(WIDGET) {
        let kind = KINDS.iter().find(|(name, _)| contains_phrase(&text, name)).map(|(_, kind)| *kind);
        let on = after(tokens, REMOVE).or_else(|| after(tokens, QUIT)).is_none();
        return Some(kind.map_or(Command::ShowDesktop, |kind| Command::SetWidget { kind, on }));
    }
    has(WALLPAPER).then_some(Command::ShowDesktop)
}
