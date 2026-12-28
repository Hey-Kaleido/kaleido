//! The one list of tools. Every model chooses from it, in its own format, and every answer is checked against it.
use crate::{Appearance, AppRole, AwakeSpan, Browser, BrowserAction, CallAction, Command, HIGHEST_COUNT, MissingDetail, MusicAction, MusicService, Repeat, SearchPlace, StudioAction, SystemTool, Theme, VolumeChange, WidgetKind, When, parser::calculator, parser::steps::{MOST_STEPS, in_context}, parser::tools::{VOLUME_STEP, is_site}};
use jiff::{ToSpan, ZonedDateTime, civil::DateTime};

const LONGEST_MINUTES: u32 = 24 * 60;
const EVENT_MINUTES: u32 = 60;
const FOCUS_MINUTES: u32 = 25;
/// What a model writes for a value the user did not say.
pub const NONE: &str = "none";

/// What a parameter accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamKind {
    /// Any text that is not blank.
    Text,
    /// Any text, or none.
    MaybeText,
    /// Arithmetic or a change of units, in digits and signs.
    Formula,
    /// A date, with or without time, or none.
    Moment,
    /// An hour of the day, or none.
    Hour,
    /// Minutes, up to one day, or none.
    Minutes,
    /// From 0 to 100, or none.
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
    /// What to write in it, when its name is not enough.
    pub about: &'static str,
    /// What it accepts.
    pub kind: ParamKind,
}

/// Something Kaleido can do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tool {
    /// How a model names it. Small models follow names more than explanations, so it says the result.
    pub id: &'static str,
    /// When it is the right one.
    pub purpose: &'static str,
    /// What it needs, in order.
    pub params: &'static [Param],
}

const fn param(name: &'static str, about: &'static str, kind: ParamKind) -> Param {
    Param { name, about, kind }
}

const fn tool(id: &'static str, purpose: &'static str, params: &'static [Param]) -> Tool {
    Tool { id, purpose, params }
}

const PLAYER: Param = param("player", "the app the user named, or any", ParamKind::OneOf(&["any", "spotify", "apple_music"]));
const BROWSER: Param =
    param("browser", "the browser the user named, or any", ParamKind::OneOf(&["any", "safari", "chrome", "edge", "brave", "vivaldi", "firefox"]));
const TITLE: Param = param("title", "what to do or what happens, in the language and words of the user, without the moment; none if not said", ParamKind::MaybeText);
const WHEN: Param = param("when", "the moment the user said", ParamKind::Moment);
const REPEATS: Param =
    param("repeats", "only when the user says it comes back", ParamKind::OneOf(&["never", "daily", "weekdays", "weekly", "monthly"]));
const MINUTES: Param = param("minutes", "how long it lasts, in minutes; none if the user gave no length", ParamKind::Minutes);
const APP_KIND: Param = param(
    "kind",
    "named when the user said the app's own name; otherwise the kind of app",
    ParamKind::OneOf(&[
        "named", "calendar", "browser", "mail", "music", "notes", "terminal", "files", "messages", "maps", "photos", "reminders", "calculator", "settings", "store",
    ]),
);
const APP_NAME: Param = param("app", "the app as the user called it", ParamKind::Text);
const CHANGE: Param = param("change", "", ParamKind::OneOf(&["louder", "softer", "silent", "sound_again", "exact"]));
const LEVEL: Param = param("percent", "the level the user asked for; none if the user gave no level", ParamKind::Percent);
const ON_OFF: Param = param("state", "", ParamKind::OneOf(&["on", "off"]));
const START_STOP: Param = param("state", "", ParamKind::OneOf(&["start", "stop"]));

/// Every tool, the most used first.
pub const TOOLS: &[Tool] = &[
    tool("play_music", "start music: a song, artist, genre, mood or playlist", &[param("what", "what to play, in the user's own words, without the app; none if they only want music", ParamKind::MaybeText), PLAYER]),
    tool(
        "control_music",
        "the music already playing: pause, resume, next song, previous song, again, shuffle, like",
        &[param("action", "", ParamKind::OneOf(&["pause", "resume", "next", "previous", "repeat", "play_once", "shuffle", "in_order", "favorite"])), PLAYER],
    ),
    tool("name_song", "tell which song is playing", &[]),
    tool("show_lyrics", "show the words of the song", &[]),
    tool("set_volume", "how loud the computer sounds: louder, softer, silent, a level", &[CHANGE, LEVEL]),
    tool("set_app_volume", "how loud one single app sounds", &[APP_NAME, CHANGE, LEVEL]),
    tool("show_mixer", "see the volume of each app", &[]),
    tool("create_event", "a meeting or an appointment with a time", &[TITLE, WHEN, MINUTES, REPEATS]),
    tool("create_reminder", "something the user must do or not forget", &[TITLE, WHEN, REPEATS]),
    tool("create_note", "write down a fact or an idea, whatever it is about", &[param("text", "all of what to write down, in the user's own words", ParamKind::Text)]),
    tool("show_day", "show the user's own events and pending things", &[]),
    tool("start_timer", "a countdown, an alarm in some minutes, or a focus session", &[MINUTES]),
    tool("stop_timer", "cancel the countdown", &[]),
    tool("open_app", "open an app of this computer: calculator, mail, camera, any", &[APP_KIND, APP_NAME]),
    tool("close_app", "close an app of this computer", &[APP_KIND, APP_NAME]),
    tool("open_website", "go to a web address, such as example.com", &[param("address", "such as example.com", ParamKind::Site), BROWSER]),
    tool(
        "search",
        "find a page, video, place, route or file",
        &[
            param("place", "", ParamKind::OneOf(&["web", "youtube", "maps", "files"])),
            param("query", "what to look for, in the user's own words", ParamKind::Text),
            BROWSER,
        ],
    ),
    tool(
        "browser_tab",
        "the web page on screen: reload, go back, new tab, close the tab, copy its link",
        &[param("action", "", ParamKind::OneOf(&["new", "private", "reload", "back", "forward", "close", "copy_link"])), BROWSER],
    ),
    tool("go_to_tab", "show a browser tab that is already open", &[param("name", "the name of the tab or page", ParamKind::Text), BROWSER]),
    tool("write_mail", "draft a mail to someone", &[param("text", "what the mail says, in the user's own words", ParamKind::Text)]),
    tool(
        "keep_awake",
        "stop the computer from sleeping",
        &[MINUTES, param("until", "the hour of the clock when it ends, as 24-hour HH:MM; otherwise none", ParamKind::Hour)],
    ),
    tool("let_sleep", "let the computer sleep again", &[]),
    tool("set_appearance", "dark or light windows", &[param("look", "", ParamKind::OneOf(&["dark", "light"]))]),
    tool("screen_off", "turn the display off", &[]),
    tool("screenshot", "take a picture of the screen", &[]),
    tool("copy_from_screen", "copy a text, a code or a color seen on the screen", &[param("what", "", ParamKind::OneOf(&["text", "color"]))]),
    tool("record_screen", "record a video of the screen", &[START_STOP]),
    tool("set_microphone", "microphone on or off, so nobody hears the user", &[ON_OFF]),
    tool("voice_call", "the Discord call under way", &[param("action", "", ParamKind::OneOf(&["mute", "unmute", "deafen", "undeafen", "leave"]))]),
    tool(
        "live_stream",
        "start or stop recording or broadcasting with OBS",
        &[param("action", "", ParamKind::OneOf(&["record", "stop_recording", "go_live", "end_stream"]))],
    ),
    tool("show_twitch_chat", "open, activate or display the Twitch chat panel in Kaleido, independently of OBS", &[]),
    tool("hide_twitch_chat", "close or hide the Twitch chat panel in Kaleido", &[]),
    tool("set_wifi", "Wi-Fi on or off", &[ON_OFF]),
    tool("open_bluetooth", "open the Bluetooth settings", &[]),
    tool("show_weather", "weather in the user's town", &[]),
    tool("show_battery", "battery left", &[]),
    tool("show_storage", "free disk space", &[]),
    tool("show_load", "why the computer is slow or hot", &[]),
    tool("show_copied", "show the texts copied before", &[]),
    tool("use_copied", "explain, summarize or translate the text the user just copied", &[]),
    tool("calculate", "arithmetic or a change of units", &[param("expression", "with digits and signs, such as 12*7, 80*15/100 or 10 km to mi", ParamKind::Formula)]),
    tool("count_aloud", "count numbers out loud", &[param("from", "1 if not said", ParamKind::Count), param("to", "", ParamKind::Count)]),
    tool(
        "set_widget",
        "show or hide a widget on the desktop",
        &[param("widget", "", ParamKind::OneOf(&["clock", "day", "music", "focus", "load", "week", "weather"])), ON_OFF],
    ),
    tool("choose_desktop", "choose widgets or a wallpaper", &[]),
    tool("show_controls", "see the quick controls", &[]),
    tool("set_color", "the color of Kaleido itself", &[param("color", "", ParamKind::OneOf(&["black", "graphite", "dusk", "ocean", "forest", "orchid"]))]),
    tool("run_shortcut", "run a Shortcut the user made", &[param("name", "its name", ParamKind::Text)]),
    tool("show_help", "show what Kaleido can do", &[]),
];

enum Value {
    Text(String),
    Moment(Option<When>),
    /// Minutes since midnight.
    Hour(Option<u16>),
    Number(Option<u32>),
}

/// The tool with that name.
pub fn find(id: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|tool| tool.id == id)
}

/// The list as a large model reads it, one line per tool.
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
    let tool = find(id)?;
    let parts: Vec<String> = rest.map(|rest| rest.splitn(tool.params.len().max(1), '|').map(str::to_owned).collect()).unwrap_or_default();
    command(tool, &parts, now)
}

/// Reads one proposal per line, in order. One bad line spoils all of them.
pub fn read_steps(answer: &str, now: &ZonedDateTime) -> Option<Vec<Command>> {
    let lines: Vec<_> = answer.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
    if !(1..=MOST_STEPS).contains(&lines.len()) {
        return None;
    }
    lines.into_iter().map(|line| read(line, now)).collect::<Option<Vec<_>>>().map(in_context)
}

/// The command of a tool with one text per parameter. None when a value is not what the parameter accepts.
pub fn command(tool: &Tool, texts: &[String], now: &ZonedDateTime) -> Option<Command> {
    if texts.len() != tool.params.len() {
        return None;
    }
    let values = tool.params.iter().zip(texts).map(|(param, text)| value(param.kind, text.trim(), now)).collect::<Option<Vec<_>>>()?;
    build(tool.id, values, now)
}

fn hint(param: &Param) -> String {
    match param.kind {
        ParamKind::OneOf(words) => words.join(" or "),
        ParamKind::Moment => "YYYY-MM-DDTHH:MM or YYYY-MM-DD or none".into(),
        ParamKind::Site => "example.com".into(),
        _ if param.about.is_empty() => param.name.into(),
        _ => format!("{} ({})", param.name, param.about),
    }
}

fn value(kind: ParamKind, text: &str, now: &ZonedDateTime) -> Option<Value> {
    let is_none = text.is_empty() || text.eq_ignore_ascii_case(NONE);
    let number = |range: std::ops::RangeInclusive<u32>| text.parse::<u32>().ok().filter(|number| range.contains(number)).map(|number| Value::Number(Some(number)));
    match kind {
        ParamKind::Text | ParamKind::Formula => (!is_none).then(|| Value::Text(text.into())),
        ParamKind::MaybeText => Some(Value::Text(if is_none { String::new() } else { text.into() })),
        ParamKind::Moment if is_none => Some(Value::Moment(None)),
        ParamKind::Moment => Some(Value::Moment(Some(moment(text, now)?))),
        ParamKind::Hour if is_none => Some(Value::Hour(None)),
        ParamKind::Hour => {
            let hour: jiff::civil::Time = text.parse().ok()?;
            Some(Value::Hour(Some(hour.hour() as u16 * 60 + hour.minute() as u16)))
        }
        ParamKind::Minutes | ParamKind::Percent if is_none => Some(Value::Number(None)),
        ParamKind::Minutes => number(1..=LONGEST_MINUTES),
        ParamKind::Percent => number(0..=100),
        ParamKind::Count => number(0..=HIGHEST_COUNT),
        ParamKind::Site => {
            let address = text.trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/').to_lowercase();
            is_site(&address).then_some(Value::Text(address))
        }
        ParamKind::OneOf(words) => words.contains(&text).then(|| Value::Text(text.into())),
    }
}

fn moment(text: &str, now: &ZonedDateTime) -> Option<When> {
    let at = text.parse::<DateTime>().ok()?.to_zoned_datetime(now.time_zone().clone()).ok()?.timestamp();
    Some(When { at, has_time: text.contains('T') })
}

/// Values in the order of the parameters. Their kinds were already checked.
struct Values(std::vec::IntoIter<Value>);

impl Values {
    fn text(&mut self) -> String {
        if let Some(Value::Text(text)) = self.0.next() { text } else { String::new() }
    }

    fn number(&mut self) -> Option<u32> {
        if let Some(Value::Number(number)) = self.0.next() { number } else { None }
    }

    fn moment(&mut self) -> Option<When> {
        if let Some(Value::Moment(moment)) = self.0.next() { moment } else { None }
    }

    fn hour(&mut self) -> Option<u16> {
        if let Some(Value::Hour(hour)) = self.0.next() { hour } else { None }
    }
}

fn build(id: &str, values: Vec<Value>, now: &ZonedDateTime) -> Option<Command> {
    let mut values = Values(values.into_iter());
    let tool = match id {
        "play_music" => {
            let (query, service) = (values.text(), player(&values.text()));
            // Without a name it is about what already plays.
            return Some(if query.is_empty() { Command::Music { action: MusicAction::Play, service } } else { Command::PlayMusic { query, service } });
        }
        "control_music" => return Some(Command::Music { action: music_action(&values.text())?, service: player(&values.text()) }),
        "name_song" => return Some(Command::NameSong),
        "show_lyrics" => return Some(Command::ShowLyrics),
        "set_volume" => match (values.text().as_str(), values.number()) {
            ("silent", _) => SystemTool::Mute { on: true },
            ("sound_again", _) => SystemTool::Mute { on: false },
            (_, Some(percent)) => SystemTool::SetVolume { percent: u8::try_from(percent).ok()? },
            ("louder", None) => SystemTool::ChangeVolume { points: VOLUME_STEP },
            ("softer", None) => SystemTool::ChangeVolume { points: -VOLUME_STEP },
            _ => return None,
        },
        "set_app_volume" => {
            let name = values.text();
            let change = match (values.text().as_str(), values.number()) {
                ("silent", _) => VolumeChange::Set { percent: 0 },
                ("sound_again", _) => VolumeChange::Set { percent: 100 },
                (_, Some(percent)) => VolumeChange::Set { percent: u8::try_from(percent).ok()? },
                ("louder", None) => VolumeChange::Move { points: VOLUME_STEP },
                ("softer", None) => VolumeChange::Move { points: -VOLUME_STEP },
                _ => return Some(Command::ShowMixer),
            };
            return Some(Command::SetAppVolume { name, change });
        }
        "show_mixer" => return Some(Command::ShowMixer),
        "create_event" => return event(&mut values),
        "create_reminder" => {
            let (title, when) = (capital(&values.text()), values.moment());
            if title.is_empty() {
                return Some(Command::Incomplete { missing: MissingDetail::Title });
            }
            let repeats = repeat(&values.text());
            // What comes back needs a first time.
            let when = when.or_else(|| repeats.as_ref().and_then(|_| Some(When { at: now.start_of_day().ok()?.timestamp(), has_time: false })));
            return Some(Command::CreateReminder { title, when, repeats });
        }
        "create_note" => SystemTool::CreateNote { text: capital(&values.text()) },
        "show_day" => return Some(Command::ShowDay),
        "start_timer" => return Some(Command::StartTimer { minutes: values.number().unwrap_or(FOCUS_MINUTES) }),
        "stop_timer" => return Some(Command::StopTimer),
        "open_app" => {
            let (role, name) = (role(&values.text()), values.text());
            let address = name.to_lowercase();
            // A browser with an address for a name is that page.
            if role == Some(AppRole::Browser) && is_site(&address) { SystemTool::OpenSite { address } } else { SystemTool::OpenApp { role, name } }
        }
        "close_app" => {
            let role = role(&values.text());
            SystemTool::QuitApp { role, name: values.text() }
        }
        "open_website" => match (values.text(), Browser::named(&values.text())) {
            (address, None) => SystemTool::OpenSite { address },
            (address, browser) => return Some(Command::Browser { action: BrowserAction::Open { address }, browser }),
        },
        "search" => match (search_place(&values.text())?, values.text(), Browser::named(&values.text())) {
            (SearchPlace::Web, query, Some(browser)) => return Some(Command::Browser { action: BrowserAction::Search { query }, browser: Some(browser) }),
            (place, query, _) => SystemTool::Search { place, query },
        },
        "browser_tab" => return Some(Command::Browser { action: tab_action(&values.text())?, browser: Browser::named(&values.text()) }),
        "go_to_tab" => return Some(Command::Browser { action: BrowserAction::FindTab { name: values.text() }, browser: Browser::named(&values.text()) }),
        "write_mail" => SystemTool::DraftMail { text: capital(&values.text()) },
        "keep_awake" => {
            let span = match (values.number(), values.hour()) {
                (_, Some(minute)) => AwakeSpan::UntilMinute(minute),
                (Some(minutes), None) => AwakeSpan::Minutes(minutes),
                (None, None) => AwakeSpan::Indefinite,
            };
            return Some(Command::StartAwake { span });
        }
        "let_sleep" => return Some(Command::StopAwake),
        "set_appearance" => SystemTool::SetAppearance { look: if values.text() == "dark" { Appearance::Dark } else { Appearance::Light } },
        "screen_off" => SystemTool::SleepDisplay,
        "screenshot" => SystemTool::Screenshot,
        "copy_from_screen" if values.text() == "color" => SystemTool::PickColor,
        "copy_from_screen" => SystemTool::ReadScreen,
        "record_screen" => SystemTool::RecordScreen { on: values.text() == "start" },
        // The microphone is on when it is not muted.
        "set_microphone" => SystemTool::MuteMicrophone { on: values.text() == "off" },
        "voice_call" => return Some(Command::Call { action: call_action(&values.text())? }),
        "live_stream" => return stream(&values.text()),
        "show_twitch_chat" => return Some(Command::ShowChat { on: true }),
        "hide_twitch_chat" => return Some(Command::ShowChat { on: false }),
        "set_wifi" => SystemTool::SetWifi { on: values.text() == "on" },
        "open_bluetooth" => SystemTool::OpenBluetooth,
        "show_weather" => return Some(Command::ShowWeather),
        "show_battery" => SystemTool::Battery,
        "show_storage" => SystemTool::Storage,
        "show_load" => SystemTool::Load,
        "show_copied" => return Some(Command::ShowClips),
        "use_copied" => return Some(Command::AskAboutClipboard),
        "calculate" => return Some(Command::Show { text: calculator::answer(&values.text())? }),
        "count_aloud" => return Some(Command::Count { from: values.number()?, to: values.number()? }),
        "set_widget" => return Some(Command::SetWidget { kind: widget(&values.text())?, on: values.text() == "on" }),
        "choose_desktop" => return Some(Command::ShowDesktop),
        "show_controls" => return Some(Command::ShowControls),
        "set_color" => return Some(Command::SetTheme { theme: theme(&values.text())? }),
        "run_shortcut" => SystemTool::RunShortcut { name: values.text() },
        "show_help" => return Some(Command::Help),
        _ => return None,
    };
    Some(Command::System { tool })
}

fn event(values: &mut Values) -> Option<Command> {
    let title = capital(&values.text());
    if title.is_empty() {
        return Some(Command::Incomplete { missing: MissingDetail::Title });
    }
    let Some(start) = values.moment().filter(|when| when.has_time) else { return Some(Command::Incomplete { missing: MissingDetail::Time }) };
    let minutes = values.number().unwrap_or(EVENT_MINUTES);
    let end = start.at.checked_add(i64::from(minutes).minutes()).ok()?;
    Some(Command::CreateEvent { title, start: start.at, end, repeats: repeat(&values.text()) })
}

fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

fn player(name: &str) -> Option<MusicService> {
    match name {
        "spotify" => Some(MusicService::Spotify),
        "apple_music" => Some(MusicService::AppleMusic),
        _ => None,
    }
}

fn repeat(name: &str) -> Option<Repeat> {
    match name {
        "daily" => Some(Repeat::Daily),
        "weekdays" => Some(Repeat::Days { days: (1..=5).collect() }),
        "weekly" => Some(Repeat::Weekly),
        "monthly" => Some(Repeat::Monthly),
        _ => None,
    }
}

fn role(kind: &str) -> Option<AppRole> {
    Some(match kind {
        "calendar" => AppRole::Calendar,
        "browser" => AppRole::Browser,
        "mail" => AppRole::Mail,
        "music" => AppRole::Music,
        "notes" => AppRole::Notes,
        "terminal" => AppRole::Terminal,
        "files" => AppRole::Files,
        "messages" => AppRole::Messages,
        "maps" => AppRole::Maps,
        "photos" => AppRole::Photos,
        "reminders" => AppRole::Reminders,
        "calculator" => AppRole::Calculator,
        "settings" => AppRole::SystemSettings,
        "store" => AppRole::Store,
        _ => return None,
    })
}

fn search_place(name: &str) -> Option<SearchPlace> {
    Some(match name {
        "web" => SearchPlace::Web,
        "youtube" => SearchPlace::YouTube,
        "maps" => SearchPlace::Maps,
        "files" => SearchPlace::Files,
        _ => return None,
    })
}

fn tab_action(name: &str) -> Option<BrowserAction> {
    Some(match name {
        "new" => BrowserAction::NewTab,
        "private" => BrowserAction::PrivateWindow,
        "reload" => BrowserAction::Reload,
        "back" => BrowserAction::Back,
        "forward" => BrowserAction::Forward,
        "close" => BrowserAction::CloseTab,
        "copy_link" => BrowserAction::CopyAddress,
        _ => return None,
    })
}

fn music_action(name: &str) -> Option<MusicAction> {
    Some(match name {
        "pause" => MusicAction::Pause,
        "resume" => MusicAction::Play,
        "next" => MusicAction::Next,
        "previous" => MusicAction::Previous,
        "shuffle" => MusicAction::Shuffle,
        "in_order" => MusicAction::InOrder,
        "repeat" => MusicAction::Repeat,
        "play_once" => MusicAction::PlayOnce,
        "favorite" => MusicAction::Favorite,
        _ => return None,
    })
}

fn call_action(name: &str) -> Option<CallAction> {
    Some(match name {
        "mute" => CallAction::Mute,
        "unmute" => CallAction::Unmute,
        "deafen" => CallAction::Deafen,
        "undeafen" => CallAction::Undeafen,
        "leave" => CallAction::Leave,
        _ => return None,
    })
}

fn stream(name: &str) -> Option<Command> {
    let action = match name {
        "record" => StudioAction::StartRecording,
        "stop_recording" => StudioAction::StopRecording,
        "go_live" => StudioAction::StartStream,
        "end_stream" => StudioAction::StopStream,
        _ => return None,
    };
    Some(Command::Studio { action })
}

fn widget(name: &str) -> Option<WidgetKind> {
    Some(match name {
        "clock" => WidgetKind::Clock,
        "day" => WidgetKind::Day,
        "music" => WidgetKind::Music,
        "focus" => WidgetKind::Focus,
        "load" => WidgetKind::Load,
        "week" => WidgetKind::Week,
        "weather" => WidgetKind::Weather,
        _ => return None,
    })
}

fn theme(name: &str) -> Option<Theme> {
    Some(match name {
        "black" => Theme::Black,
        "graphite" => Theme::Graphite,
        "dusk" => Theme::Dusk,
        "ocean" => Theme::Ocean,
        "forest" => Theme::Forest,
        "orchid" => Theme::Orchid,
        _ => return None,
    })
}
