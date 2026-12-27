//! The one list of tools. The model's instructions are written from it, and its answers are checked against it.
use crate::{Appearance, AwakeSpan, CallAction, Command, HIGHEST_COUNT, MusicAction, MusicService, SearchPlace, StudioAction, SystemTool, Theme, VolumeChange, WidgetKind, When, parser::apps, parser::tools::{is_site, open}};
use jiff::{Timestamp, ToSpan, ZonedDateTime, civil::DateTime};

const LONGEST_MINUTES: u32 = 24 * 60;

/// What a parameter accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamKind {
    /// Any text that is not blank.
    Text,
    /// A date and time.
    Moment,
    /// A date, with or without time, or a dash when there is none.
    MaybeMoment,
    /// Minutes, up to one day.
    Minutes,
    /// From 0 to 100.
    Percent,
    /// A whole number to count from or to.
    Count,
    /// A web address without its scheme.
    Site,
    /// One of these words.
    OneOf(&'static [&'static str]),
}

/// One value a tool needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Param {
    /// What it means.
    pub name: &'static str,
    /// What it accepts.
    pub kind: ParamKind,
}

/// Something Kaleido can do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tool {
    /// How a model names it.
    pub id: &'static str,
    /// When it is the right one.
    pub purpose: &'static str,
    /// What it needs, in order.
    pub params: &'static [Param],
}

const fn param(name: &'static str, kind: ParamKind) -> Param {
    Param { name, kind }
}

const fn tool(id: &'static str, purpose: &'static str, params: &'static [Param]) -> Tool {
    Tool { id, purpose, params }
}

const ON_OFF: ParamKind = ParamKind::OneOf(&["on", "off"]);

/// Every tool, the most used first.
pub const TOOLS: &[Tool] = &[
    tool(
        "EVENT",
        "add an event to the calendar",
        &[param("start", ParamKind::Moment), param("minutes", ParamKind::Minutes), param("title", ParamKind::Text)],
    ),
    tool("REMINDER", "remember to do something", &[param("when", ParamKind::MaybeMoment), param("title", ParamKind::Text)]),
    tool("TIMER", "start a countdown or a focus session", &[param("minutes", ParamKind::Minutes)]),
    tool("STOP_TIMER", "cancel the countdown", &[]),
    tool("NOTE", "write something down", &[param("text", ParamKind::Text)]),
    tool("DAY", "see today's events and reminders", &[]),
    tool(
        "OPEN",
        "open an app; for a kind of app use calendar, browser, mail, music, notes, terminal, files, messages, maps, photos or settings",
        &[param("app", ParamKind::Text)],
    ),
    tool("QUIT", "close an app", &[param("app", ParamKind::Text)]),
    tool("SITE", "open a website the user named", &[param("address", ParamKind::Site)]),
    tool(
        "SEARCH",
        "look something up, find a video, a place or a file",
        &[param("place", ParamKind::OneOf(&["web", "youtube", "maps", "files"])), param("query", ParamKind::Text)],
    ),
    tool("MUSIC", "control what is playing", &[param("action", ParamKind::OneOf(&["play", "pause", "next", "previous"]))]),
    tool(
        "PLAY",
        "play a song, an artist, an album or a playlist by its name",
        &[param("service", ParamKind::OneOf(&["any", "spotify", "apple-music"])), param("name", ParamKind::Text)],
    ),
    tool("VOLUME", "set the volume", &[param("percent", ParamKind::Percent)]),
    tool("APP_VOLUME", "set the volume of one app; 0 silences it", &[param("app", ParamKind::Text), param("percent", ParamKind::Percent)]),
    tool("MIXER", "see the volume of each app", &[]),
    tool("SILENCE", "silence the speakers, or let them sound again", &[param("state", ON_OFF)]),
    tool("MICROPHONE", "turn the microphone on or off for every app", &[param("state", ON_OFF)]),
    tool("CALL", "act on the current voice call", &[param("action", ParamKind::OneOf(&["mute", "unmute", "deafen", "undeafen", "leave"]))]),
    tool("LOOK", "switch windows to light or dark", &[param("look", ParamKind::OneOf(&["light", "dark"]))]),
    tool("SCREEN_OFF", "turn the screen off", &[]),
    tool("SCREENSHOT", "take a screenshot", &[]),
    tool("READ_SCREEN", "copy the text or the QR code in a window", &[]),
    tool("PICK_COLOR", "copy the color of a point on the screen", &[]),
    tool("RECORD_SCREEN", "start or finish a recording of the screen", &[param("state", ParamKind::OneOf(&["start", "stop"]))]),
    tool(
        "OBS",
        "use OBS, only when the user names it or wants to stream live",
        &[param("action", ParamKind::OneOf(&["record", "stop-recording", "go-live", "end-stream"]))],
    ),
    tool("CHAT", "show or hide the chat of the user's own stream", &[param("state", ParamKind::OneOf(&["show", "hide"]))]),
    tool(
        "THEME",
        "change the color of Kaleido itself",
        &[param("theme", ParamKind::OneOf(&["black", "graphite", "dusk", "ocean", "forest", "orchid"]))],
    ),
    tool("CONTROLS", "see the quick controls: volume, microphone, Wi-Fi", &[]),
    tool("WIFI", "turn Wi-Fi on or off", &[param("state", ON_OFF)]),
    tool("BLUETOOTH", "open the Bluetooth settings", &[]),
    tool(
        "WIDGET",
        "show or hide a widget on the desktop",
        &[param("widget", ParamKind::OneOf(&["clock", "day", "music", "focus", "load", "week"])), param("state", ON_OFF)],
    ),
    tool("DESKTOP", "choose widgets or a wallpaper", &[]),
    tool("LYRICS", "see the words of the song that is playing", &[]),
    tool("SHORTCUT", "run an automation the user made", &[param("name", ParamKind::Text)]),
    tool("MAIL", "write a mail draft", &[param("text", ParamKind::Text)]),
    tool("CLIPS", "see what was copied lately", &[]),
    tool("BATTERY", "know how much battery is left", &[]),
    tool("STORAGE", "know how much disk space is left", &[]),
    tool("LOAD", "know how busy the processor, graphics and memory are", &[]),
    tool("COUNT", "count numbers out loud; a very long count is only started", &[param("from", ParamKind::Count), param("to", ParamKind::Count)]),
    tool("AWAKE", "keep the computer awake", &[param("minutes", ParamKind::Minutes)]),
    tool("LET_SLEEP", "let the computer sleep again", &[]),
];

enum Value {
    Text(String),
    Moment(Option<When>),
    Number(u32),
}

/// The list as a model reads it, one line per tool.
pub fn describe() -> String {
    let line = |tool: &Tool| {
        let params: String = tool.params.iter().map(|param| format!("|{}", hint(param))).collect();
        format!("{}{params} : {}", tool.id, tool.purpose)
    };
    TOOLS.iter().map(line).collect::<Vec<_>>().join("\n")
}

/// Reads a one-line proposal. Anything outside the list, or with a value its tool does not accept, is not one.
pub fn read(answer: &str, now: &ZonedDateTime) -> Option<Command> {
    let line = answer.trim();
    if line.contains('\n') {
        return None;
    }
    let (id, rest) = line.split_once('|').map_or((line, None), |(id, rest)| (id.trim(), Some(rest)));
    let tool = TOOLS.iter().find(|tool| tool.id == id)?;
    let parts: Vec<&str> = rest.map(|rest| rest.splitn(tool.params.len().max(1), '|').collect()).unwrap_or_default();
    if parts.len() != tool.params.len() {
        return None;
    }
    let values = tool.params.iter().zip(parts).map(|(param, part)| value(param.kind, part.trim(), now)).collect::<Option<Vec<_>>>()?;
    command(tool.id, values)
}

fn hint(param: &Param) -> String {
    match param.kind {
        ParamKind::Text | ParamKind::Minutes | ParamKind::Count => param.name.into(),
        ParamKind::Moment => "YYYY-MM-DDTHH:MM".into(),
        ParamKind::MaybeMoment => "YYYY-MM-DDTHH:MM or YYYY-MM-DD or -".into(),
        ParamKind::Percent => format!("{} from 0 to 100", param.name),
        ParamKind::Site => "example.com".into(),
        ParamKind::OneOf(words) => words.join(" or "),
    }
}

fn value(kind: ParamKind, text: &str, now: &ZonedDateTime) -> Option<Value> {
    let number = |range: std::ops::RangeInclusive<u32>| text.parse::<u32>().ok().filter(|number| range.contains(number)).map(Value::Number);
    match kind {
        ParamKind::Text => (!text.is_empty()).then(|| Value::Text(text.into())),
        ParamKind::Moment => moment(text, now).filter(|when| when.has_time).map(|when| Value::Moment(Some(when))),
        ParamKind::MaybeMoment if text == "-" => Some(Value::Moment(None)),
        ParamKind::MaybeMoment => Some(Value::Moment(Some(moment(text, now)?))),
        ParamKind::Minutes => number(1..=LONGEST_MINUTES),
        ParamKind::Percent => number(0..=100),
        ParamKind::Count => number(0..=HIGHEST_COUNT),
        ParamKind::Site => is_site(text).then(|| Value::Text(text.to_lowercase())),
        ParamKind::OneOf(words) => words.contains(&text).then(|| Value::Text(text.into())),
    }
}

fn moment(text: &str, now: &ZonedDateTime) -> Option<When> {
    let at: Timestamp = text.parse::<DateTime>().ok()?.to_zoned_datetime(now.time_zone().clone()).ok()?.timestamp();
    Some(When { at, has_time: text.contains('T') })
}

fn command(id: &str, values: Vec<Value>) -> Option<Command> {
    let mut values = values.into_iter();
    let system = |tool| Some(Command::System { tool });
    let mut next = || values.next();
    match (id, next(), next(), next()) {
        ("EVENT", Some(Value::Moment(Some(when))), Some(Value::Number(minutes)), Some(Value::Text(title))) => {
            Some(Command::CreateEvent { title, start: when.at, end: when.at.checked_add(i64::from(minutes).minutes()).ok()?, repeats: None })
        }
        ("REMINDER", Some(Value::Moment(when)), Some(Value::Text(title)), _) => Some(Command::CreateReminder { title, when, repeats: None }),
        ("TIMER", Some(Value::Number(minutes)), ..) => Some(Command::StartTimer { minutes }),
        ("STOP_TIMER", ..) => Some(Command::StopTimer),
        ("NOTE", Some(Value::Text(text)), ..) => system(SystemTool::CreateNote { text }),
        ("DAY", ..) => Some(Command::ShowDay),
        ("OPEN", Some(Value::Text(name)), ..) => system(open(name)),
        ("QUIT", Some(Value::Text(name)), ..) => system(SystemTool::QuitApp { role: apps::role(&name), name }),
        ("SITE", Some(Value::Text(address)), ..) => system(SystemTool::OpenSite { address }),
        ("SEARCH", Some(Value::Text(place)), Some(Value::Text(query)), _) => {
            let place = match place.as_str() {
                "web" => SearchPlace::Web,
                "youtube" => SearchPlace::YouTube,
                "maps" => SearchPlace::Maps,
                "files" => SearchPlace::Files,
                _ => return None,
            };
            system(SystemTool::Search { place, query })
        }
        ("MUSIC", Some(Value::Text(action)), ..) => {
            let action = match action.as_str() {
                "play" => MusicAction::Play,
                "pause" => MusicAction::Pause,
                "next" => MusicAction::Next,
                "previous" => MusicAction::Previous,
                _ => return None,
            };
            Some(Command::Music { action })
        }
        ("PLAY", Some(Value::Text(service)), Some(Value::Text(query)), _) => {
            let service = match service.as_str() {
                "spotify" => Some(MusicService::Spotify),
                "apple-music" => Some(MusicService::AppleMusic),
                _ => None,
            };
            Some(Command::PlayMusic { query, service })
        }
        ("VOLUME", Some(Value::Number(percent)), ..) => system(SystemTool::SetVolume { percent: u8::try_from(percent).ok()? }),
        ("SILENCE", Some(Value::Text(state)), ..) => system(SystemTool::Mute { on: state == "on" }),
        // The microphone is on when it is not muted.
        ("MICROPHONE", Some(Value::Text(state)), ..) => system(SystemTool::MuteMicrophone { on: state == "off" }),
        ("CALL", Some(Value::Text(action)), ..) => {
            let action = match action.as_str() {
                "mute" => CallAction::Mute,
                "unmute" => CallAction::Unmute,
                "deafen" => CallAction::Deafen,
                "undeafen" => CallAction::Undeafen,
                "leave" => CallAction::Leave,
                _ => return None,
            };
            Some(Command::Call { action })
        }
        ("LOOK", Some(Value::Text(look)), ..) => {
            system(SystemTool::SetAppearance { look: if look == "dark" { Appearance::Dark } else { Appearance::Light } })
        }
        ("SCREEN_OFF", ..) => system(SystemTool::SleepDisplay),
        ("SCREENSHOT", ..) => system(SystemTool::Screenshot),
        ("READ_SCREEN", ..) => system(SystemTool::ReadScreen),
        ("PICK_COLOR", ..) => system(SystemTool::PickColor),
        ("RECORD_SCREEN", Some(Value::Text(state)), ..) => system(SystemTool::RecordScreen { on: state == "start" }),
        ("OBS", Some(Value::Text(action)), ..) => {
            let action = match action.as_str() {
                "record" => StudioAction::StartRecording,
                "stop-recording" => StudioAction::StopRecording,
                "go-live" => StudioAction::StartStream,
                "end-stream" => StudioAction::StopStream,
                _ => return None,
            };
            Some(Command::Studio { action })
        }
        ("APP_VOLUME", Some(Value::Text(name)), Some(Value::Number(percent)), _) => {
            Some(Command::SetAppVolume { name, change: VolumeChange::Set { percent: u8::try_from(percent).ok()? } })
        }
        ("MIXER", ..) => Some(Command::ShowMixer),
        ("CHAT", Some(Value::Text(state)), ..) => Some(Command::ShowChat { on: state == "show" }),
        ("THEME", Some(Value::Text(theme)), ..) => {
            let theme = match theme.as_str() {
                "black" => Theme::Black,
                "graphite" => Theme::Graphite,
                "dusk" => Theme::Dusk,
                "ocean" => Theme::Ocean,
                "forest" => Theme::Forest,
                "orchid" => Theme::Orchid,
                _ => return None,
            };
            Some(Command::SetTheme { theme })
        }
        ("CONTROLS", ..) => Some(Command::ShowControls),
        ("WIFI", Some(Value::Text(state)), ..) => system(SystemTool::SetWifi { on: state == "on" }),
        ("BLUETOOTH", ..) => system(SystemTool::OpenBluetooth),
        ("WIDGET", Some(Value::Text(kind)), Some(Value::Text(state)), _) => {
            let kind = match kind.as_str() {
                "clock" => WidgetKind::Clock,
                "day" => WidgetKind::Day,
                "music" => WidgetKind::Music,
                "focus" => WidgetKind::Focus,
                "load" => WidgetKind::Load,
                "week" => WidgetKind::Week,
                _ => return None,
            };
            Some(Command::SetWidget { kind, on: state == "on" })
        }
        ("DESKTOP", ..) => Some(Command::ShowDesktop),
        ("LYRICS", ..) => Some(Command::ShowLyrics),
        ("SHORTCUT", Some(Value::Text(name)), ..) => system(SystemTool::RunShortcut { name }),
        ("MAIL", Some(Value::Text(text)), ..) => system(SystemTool::DraftMail { text }),
        ("CLIPS", ..) => Some(Command::ShowClips),
        ("BATTERY", ..) => system(SystemTool::Battery),
        ("STORAGE", ..) => system(SystemTool::Storage),
        ("LOAD", ..) => system(SystemTool::Load),
        ("COUNT", Some(Value::Number(from)), Some(Value::Number(to)), _) => Some(Command::Count { from, to }),
        ("AWAKE", Some(Value::Number(minutes)), ..) => Some(Command::StartAwake { span: AwakeSpan::Minutes(minutes) }),
        ("LET_SLEEP", ..) => Some(Command::StopAwake),
        _ => None,
    }
}
