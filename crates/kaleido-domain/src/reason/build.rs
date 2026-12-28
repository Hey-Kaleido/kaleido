//! Turns what a model read into a command. Free words must come from the user; moments and amounts are never the model's.
use crate::parser::evidence::{self, quote};
use crate::parser::{apps, tools::{VOLUME_STEP, is_site, open}};
use crate::{Appearance, Browser, BrowserAction, CallAction, Command, MissingDetail, MusicAction, SearchPlace, StudioAction, SystemTool, Theme, VolumeChange, WidgetKind};
use jiff::{ToSpan, ZonedDateTime};

const EVENT_MINUTES: i64 = 60;
const FOCUS_MINUTES: i64 = 25;
const LONGEST_TIMER: i64 = 24 * 60;

/// The command of an entry of the menu. `values` follow its parameters.
pub(super) fn command(way: &str, request: &str, values: &[String], now: &ZonedDateTime) -> Option<Command> {
    let system = |tool| Some(Command::System { tool });
    let first = values.first().map_or("", |value| value.trim());
    let second = values.get(1).map_or("", |value| value.trim());
    let theirs = |value: &str| quote(value, request);
    match way {
        "play_music" => Some(play(first, request)),
        "control_music" => Some(Command::Music { action: music_action(first)?, service: evidence::service(request) }),
        "name_song" => Some(Command::NameSong),
        "lyrics" => Some(Command::ShowLyrics),
        "change_sound" => system(match (first, percent(request, now)) {
            ("mute", _) => SystemTool::Mute { on: true },
            ("unmute", _) => SystemTool::Mute { on: false },
            (_, Some(percent)) => SystemTool::SetVolume { percent },
            ("louder", None) => SystemTool::ChangeVolume { points: VOLUME_STEP },
            ("softer", None) => SystemTool::ChangeVolume { points: -VOLUME_STEP },
            _ => return None,
        }),
        "app_sound" => {
            let change = match (second, percent(request, now)) {
                ("mute", _) => VolumeChange::Set { percent: 0 },
                (_, Some(percent)) => VolumeChange::Set { percent },
                ("louder", None) => VolumeChange::Move { points: VOLUME_STEP },
                ("softer", None) => VolumeChange::Move { points: -VOLUME_STEP },
                _ => return Some(Command::ShowMixer),
            };
            Some(theirs(first).map_or(Command::ShowMixer, |name| Command::SetAppVolume { name, change }))
        }
        "calendar_event" => event(first, request, now),
        "reminder" => {
            let said = evidence::said(request, now);
            Some(match title(first, request, false, now) {
                Some(title) => Command::CreateReminder { title, when: said.when, repeats: said.repeats },
                None => Command::Incomplete { missing: MissingDetail::Title },
            })
        }
        "write_note" => system(SystemTool::CreateNote { text: evidence::note(first, request)? }),
        "show_day" => Some(Command::ShowDay),
        "weather" => Some(Command::ShowWeather),
        "start_timer" => {
            let said = evidence::said(request, now);
            // "Wake me up at seven" is also a length once the clock is known.
            let until = said.when.filter(|when| when.has_time).map(|when| (when.at.as_second() - now.timestamp().as_second() + 59) / 60);
            let bare = said.numbers.first().map(|number| i64::from(*number));
            let minutes = said.minutes.or(until).or(bare).unwrap_or(FOCUS_MINUTES);
            (1..=LONGEST_TIMER).contains(&minutes).then_some(Command::StartTimer { minutes: minutes as u32 })
        }
        "stop_timer" => Some(Command::StopTimer),
        "open_app" => system(open(app(first, request)?)),
        "close_app" => {
            let name = app(first, request)?;
            system(SystemTool::QuitApp { role: apps::role(&name), name })
        }
        "open_website" => {
            let address = first.trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/').to_lowercase();
            let name = address.trim_start_matches("www.").split('.').next()?;
            (is_site(&address) && quote(name, request).is_some()).then(|| match evidence::browser(request) {
                Some(browser) => Command::Browser { action: BrowserAction::Open { address: address.clone() }, browser: Some(browser) },
                None => Command::System { tool: SystemTool::OpenSite { address: address.clone() } },
            })
        }
        "search" => {
            let place = match first {
                "youtube" => SearchPlace::YouTube,
                "maps" => SearchPlace::Maps,
                "files" => SearchPlace::Files,
                _ => SearchPlace::Web,
            };
            let query = theirs(second).unwrap_or_else(|| request.trim().to_owned());
            match evidence::browser(request).filter(|_| place == SearchPlace::Web) {
                Some(browser) => Some(Command::Browser { action: BrowserAction::Search { query }, browser: Some(browser) }),
                None => system(SystemTool::Search { place, query }),
            }
        }
        "browser_tab" => {
            let action = match first {
                "new" => BrowserAction::NewTab,
                "private" => BrowserAction::PrivateWindow,
                "reload" => BrowserAction::Reload,
                "back" => BrowserAction::Back,
                "forward" => BrowserAction::Forward,
                "close" => BrowserAction::CloseTab,
                "copy_link" => BrowserAction::CopyAddress,
                _ => return None,
            };
            Some(Command::Browser { action, browser: evidence::browser(request) })
        }
        "go_to_tab" => {
            let name = theirs(first)?;
            // A browser named as the tab is where to look, not what to look for.
            let browser = evidence::browser(request).filter(|browser| Browser::named(&evidence::plain(&name)) != Some(*browser));
            Some(Command::Browser { action: BrowserAction::FindTab { name }, browser })
        }
        "write_mail" => system(SystemTool::DraftMail { text: evidence::mail(first, request).unwrap_or_default() }),
        "keep_awake" => Some(Command::StartAwake { span: evidence::awake_span(&evidence::said(request, now), now) }),
        "let_sleep" => Some(Command::StopAwake),
        "dark_or_light" => system(SystemTool::SetAppearance { look: if first == "light" { Appearance::Light } else { Appearance::Dark } }),
        "screen_off" => system(SystemTool::SleepDisplay),
        "screenshot" => system(SystemTool::Screenshot),
        "copy_from_screen" => system(if first == "color" { SystemTool::PickColor } else { SystemTool::ReadScreen }),
        "record_screen" => system(SystemTool::RecordScreen { on: first == "start" }),
        "microphone" => system(SystemTool::MuteMicrophone { on: first == "off" }),
        "voice_call" => Some(Command::Call { action: call_action(first)? }),
        "stream" => stream(first),
        "wifi" => system(SystemTool::SetWifi { on: first == "on" }),
        "bluetooth" => system(SystemTool::OpenBluetooth),
        "battery" => system(SystemTool::Battery),
        "disk_space" => system(SystemTool::Storage),
        "computer_load" => system(SystemTool::Load),
        "copied_before" => Some(Command::ShowClips),
        "widget" => Some(Command::SetWidget { kind: widget(first)?, on: second != "off" }),
        "island_color" => Some(Command::SetTheme { theme: theme(first)? }),
        "run_shortcut" => system(SystemTool::RunShortcut { name: theirs(first)? }),
        "count_numbers" => match evidence::said(request, now).numbers[..] {
            [to] => Some(Command::Count { from: 1, to }),
            [from, to] => Some(Command::Count { from, to }),
            _ => None,
        },
        _ => None,
    }
}

/// Without a name, or with only "music", it is about what already plays.
fn play(what: &str, request: &str) -> Command {
    let service = evidence::service(request);
    let query = quote(what, request).as_deref().and_then(evidence::music_name).or_else(|| evidence::music_name(request));
    query.map_or(Command::Music { action: MusicAction::Play, service }, |query| Command::PlayMusic { query, service })
}

fn percent(request: &str, now: &ZonedDateTime) -> Option<u8> {
    evidence::said(request, now).numbers.first().map(|number| (*number).min(100) as u8)
}

/// The model may name a kind of app in English; any other name must be the user's.
fn app(name: &str, request: &str) -> Option<String> {
    quote(name, request).or_else(|| evidence::is_role(name).then(|| name.to_owned()))
}

fn title(name: &str, request: &str, is_event: bool, now: &ZonedDateTime) -> Option<String> {
    let name = quote(name, request).unwrap_or_else(|| request.to_owned());
    Some(evidence::title(&name, is_event, now)).filter(|title| !title.is_empty())
}

fn event(name: &str, request: &str, now: &ZonedDateTime) -> Option<Command> {
    let said = evidence::said(request, now);
    let Some(title) = title(name, request, true, now) else { return Some(Command::Incomplete { missing: MissingDetail::Title }) };
    let Some(start) = said.when.filter(|when| when.has_time) else { return Some(Command::Incomplete { missing: MissingDetail::Time }) };
    let end = start.at.checked_add(said.minutes.unwrap_or(EVENT_MINUTES).minutes()).ok()?;
    Some(Command::CreateEvent { title, start: start.at, end, repeats: said.repeats })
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
        "show_chat" | "hide_chat" => return Some(Command::ShowChat { on: name == "show_chat" }),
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
