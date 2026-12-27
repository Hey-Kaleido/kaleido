//! Requests for the operating system, in every language at once.
use super::lexicon::{Phrases, lexicon};
use super::{Token, apps, browser, calculator, count, desktop, fold, joined, panels, strip, title_from, tokenize, written};
use crate::{AppRole, Appearance, CallAction, Command, SearchPlace, StudioAction, SystemTool};

pub(super) const VOLUME_STEP: i8 = 12;

/// Reads a request for the system; none when the sentence is about something else.
pub(super) fn interpret(input: &str) -> Option<Command> {
    if let Some(text) = calculator::answer(input) {
        return Some(Command::Show { text });
    }
    let say = &lexicon().requests;
    let mut tokens = tokenize(input);
    while let Some(rest) = after(&tokens, &say.polite) {
        tokens = rest;
    }
    if tokens.is_empty() {
        return None;
    }
    let text = joined(&tokens);
    let has = |phrases: &Phrases| phrases.within(&text);
    if say.help.has(&text) {
        return Some(Command::Help);
    }
    if let Some(command) = count::interpret(&tokens) {
        return Some(command);
    }
    if let Some(command) = desktop::interpret(&tokens) {
        return Some(command);
    }
    if let Some(command) = panels::interpret(&tokens, input) {
        return Some(command);
    }
    if let Some(command) = browser::interpret(&tokens) {
        return Some(command);
    }
    if let Some((rest, browser)) = browser::split(&tokens)
        && let Some(tool) = with_argument(rest)
        && let command @ Command::Browser { .. } = browser::inside(Command::System { tool }, browser)
    {
        return Some(command);
    }
    if let Some(tool) = with_argument(&tokens) {
        return Some(Command::System { tool });
    }
    if has(&say.clips) || after(&tokens, &say.clips_question).is_some() {
        return Some(Command::ShowClips);
    }
    // Beyond this point phrases may sit anywhere, so longer sentences are left alone.
    if has(&say.copied) {
        return Some(Command::AskAboutClipboard);
    }
    if tokens.len() > 8 || has(&say.agenda) {
        return None;
    }
    let says = |words: &Phrases| tokens.iter().any(|token| words.has(&token.norm));
    if let Some(action) = call(&has, &says) {
        return Some(Command::Call { action });
    }
    if let Some(action) = studio(&tokens, &has) {
        return Some(Command::Studio { action });
    }
    // A search or an app named "lyrics" was read earlier; what is left is about the song.
    if has(&say.lyrics) {
        return Some(Command::ShowLyrics);
    }
    let tool = if has(&say.stop_recording) {
        SystemTool::RecordScreen { on: false }
    } else if after(&tokens, &say.record).is_some_and(|rest| rest.is_empty()) || after(&tokens, &say.record).is_some() && says(&say.screen) {
        SystemTool::RecordScreen { on: true }
    } else if has(&say.read_screen) {
        SystemTool::ReadScreen
    } else if has(&say.pick_color) {
        SystemTool::PickColor
    } else if says(&say.microphone) && says(&say.turn_off) {
        SystemTool::MuteMicrophone { on: true }
    } else if says(&say.microphone) && says(&say.turn_on) {
        SystemTool::MuteMicrophone { on: false }
    } else if has(&say.wifi) && (says(&say.turn_off) || says(&say.turn_on)) {
        SystemTool::SetWifi { on: !says(&say.turn_off) }
    } else if says(&say.bluetooth) && (says(&say.turn_off) || says(&say.turn_on)) {
        SystemTool::OpenBluetooth
    } else if has(&say.listen) {
        open("music".into())
    } else if has(&say.load) {
        SystemTool::Load
    } else if has(&say.volume) {
        volume(&tokens)?
    } else if has(&say.battery) {
        SystemTool::Battery
    } else if has(&say.storage) {
        SystemTool::Storage
    } else if has(&say.dark) {
        SystemTool::SetAppearance { look: Appearance::Dark }
    } else if has(&say.light) {
        SystemTool::SetAppearance { look: Appearance::Light }
    } else if has(&say.screen_off) {
        SystemTool::SleepDisplay
    } else if has(&say.screenshot) {
        SystemTool::Screenshot
    } else if has(&say.unmute) {
        SystemTool::Mute { on: false }
    } else if has(&say.mute) {
        SystemTool::Mute { on: true }
    } else {
        return None;
    };
    Some(Command::System { tool })
}

fn with_argument(tokens: &[Token]) -> Option<SystemTool> {
    let say = &lexicon().requests;
    let plain = |rest: Vec<Token>| {
        let raw = written(&rest);
        (!raw.is_empty()).then_some(raw)
    };
    let titled = |rest: Vec<Token>, leading: &Phrases| Some(title_from(rest, leading, &say.ending)).filter(|title| !title.is_empty());
    if let Some(rest) = after(tokens, &say.shortcut) {
        return Some(SystemTool::RunShortcut { name: plain(trim(rest))? });
    }
    if let Some(rest) = after(tokens, &say.note) {
        return Some(SystemTool::CreateNote { text: titled(rest, &say.note_leading)? });
    }
    if let Some(rest) = after(tokens, &say.mail) {
        return Some(SystemTool::DraftMail { text: titled(rest, &say.mail_leading).unwrap_or_default() });
    }
    if let Some(rest) = after(tokens, &say.route) {
        return Some(SystemTool::Search { place: SearchPlace::Maps, query: plain(rest)? });
    }
    if let Some(rest) = after(tokens, &say.files) {
        return Some(SystemTool::Search { place: SearchPlace::Files, query: plain(trim(rest))? });
    }
    if let Some(rest) = after(tokens, &say.search) {
        let (place, rest) = place(rest);
        return Some(SystemTool::Search { place, query: plain(rest)? });
    }
    if let Some(rest) = after(tokens, &say.open) {
        let name = plain(trim(rest))?;
        // "Open the microphone" is about the microphone.
        if say.microphone.has(&fold(&name)) {
            return None;
        }
        return Some(if is_site(&name) { SystemTool::OpenSite { address: name.to_lowercase() } } else { open(name) });
    }
    if let Some(name) = after(tokens, &say.want).and_then(|rest| plain(trim(rest))).filter(|name| is_plain_role(name)) {
        return Some(open(name));
    }
    if say.leave_call.within(&joined(tokens)) {
        return None;
    }
    let name = after(tokens, &say.quit).and_then(|rest| plain(trim(rest)))?;
    let is_microphone = tokens.iter().any(|token| say.microphone.has(&token.norm));
    (!is_microphone).then(|| SystemTool::QuitApp { role: apps::role(&name), name })
}

/// Opens an app by its name or by what it is for.
pub(crate) fn open(name: String) -> SystemTool {
    SystemTool::OpenApp { role: apps::role(&name), name }
}

/// The agenda has its own page on the island, so only a clear "open" leaves it.
fn is_plain_role(name: &str) -> bool {
    apps::role(name).is_some_and(|role| !matches!(role, AppRole::Calendar | AppRole::Reminders))
}

fn call(has: &dyn Fn(&Phrases) -> bool, says: &dyn Fn(&Phrases) -> bool) -> Option<CallAction> {
    let say = &lexicon().requests;
    if has(&say.leave_call) {
        return Some(CallAction::Leave);
    }
    if has(&say.undeafen) {
        return Some(CallAction::Undeafen);
    }
    if has(&say.deafen) {
        return Some(CallAction::Deafen);
    }
    if !says(&say.call) {
        return None;
    }
    // "On Discord" also says "on", so turning off is read first.
    if says(&say.turn_off) { Some(CallAction::Mute) } else { says(&say.turn_on).then_some(CallAction::Unmute) }
}

fn studio(tokens: &[Token], has: &dyn Fn(&Phrases) -> bool) -> Option<StudioAction> {
    let say = &lexicon().requests;
    if has(&say.end_stream) {
        return Some(StudioAction::StopStream);
    }
    if has(&say.go_live) {
        return Some(StudioAction::StartStream);
    }
    if !tokens.iter().any(|token| token.norm == "obs") {
        return None;
    }
    if has(&say.stop_recording) { Some(StudioAction::StopRecording) } else { after(tokens, &say.record).map(|_| StudioAction::StartRecording) }
}

/// What follows the longest phrase that starts the sentence.
pub(super) fn after(tokens: &[Token], phrases: &Phrases) -> Option<Vec<Token>> {
    let words: Vec<_> = tokens.iter().map(|token| token.norm.as_str()).collect();
    phrases.start(&words).map(|count| tokens[count..].to_vec())
}

pub(super) fn trim(tokens: Vec<Token>) -> Vec<Token> {
    let say = &lexicon().requests;
    strip(&tokens, &say.articles, &say.ending).to_vec()
}

/// Takes "en YouTube" or "on YouTube" off either end.
fn place(mut tokens: Vec<Token>) -> (SearchPlace, Vec<Token>) {
    let text = joined(&tokens);
    for (name, place) in lexicon().places.iter() {
        for link in lexicon().requests.place_link.iter() {
            let phrase = format!("{link} {name}");
            let count = phrase.split(' ').count();
            if text.starts_with(&format!("{phrase} ")) {
                return (place, tokens.split_off(count));
            }
            if text.ends_with(&format!(" {phrase}")) {
                tokens.truncate(tokens.len() - count);
                return (place, tokens);
            }
        }
    }
    (SearchPlace::Web, tokens)
}

fn volume(tokens: &[Token]) -> Option<SystemTool> {
    let say = &lexicon().requests;
    let says = |words: &Phrases| tokens.iter().any(|token| words.has(&token.norm));
    let level = tokens.iter().find_map(|token| token.norm.trim_end_matches('%').parse::<u32>().ok());
    match level {
        Some(level) => Some(SystemTool::SetVolume { percent: level.min(100) as u8 }),
        None if says(&say.up) => Some(SystemTool::ChangeVolume { points: VOLUME_STEP }),
        None if says(&say.down) => Some(SystemTool::ChangeVolume { points: -VOLUME_STEP }),
        None if says(&say.maximum) => Some(SystemTool::SetVolume { percent: 100 }),
        None => None,
    }
}

pub(crate) fn is_site(name: &str) -> bool {
    let host = name.split('/').next().unwrap_or_default();
    let is_safe = host.chars().all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '.' | '-'));
    let ending = host.rsplit_once('.').map(|(_, ending)| ending);
    is_safe && !name.contains(' ') && ending.is_some_and(|ending| ending.len() >= 2 && ending != "app" && ending.chars().all(|c| c.is_ascii_alphabetic()))
}
