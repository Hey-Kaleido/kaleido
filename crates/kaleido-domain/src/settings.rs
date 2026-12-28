use crate::{BrainSettings, SavedMusic, SpeechSettings, Theme, Town, Wallpaper, Widget};
use jiff::{Timestamp, ToSpan, ZonedDateTime, civil::Weekday};
use serde::{Deserialize, Serialize};

/// How long a manual awake session lasts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AwakeSpan {
    /// Until turned off.
    Indefinite,
    /// For this many minutes.
    Minutes(u32),
    /// Until the next time the clock shows this minute of the day.
    UntilMinute(u16),
}

impl AwakeSpan {
    /// When a session started at `now` ends; none if it never does.
    pub fn deadline(self, now: &ZonedDateTime) -> Option<Timestamp> {
        match self {
            Self::Indefinite => None,
            Self::Minutes(minutes) => now.checked_add(i64::from(minutes).minutes()).ok().map(|z| z.timestamp()),
            Self::UntilMinute(minute) => {
                let at = |day: jiff::civil::Date| {
                    day.at((minute / 60 % 24) as i8, (minute % 60) as i8, 0, 0).to_zoned_datetime(now.time_zone().clone()).ok()
                };
                let today = at(now.date())?;
                let next = if today > *now { today } else { at(now.date().tomorrow().ok()?)? };
                Some(next.timestamp())
            }
        }
    }
}

/// Keeps the computer awake while an app runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppRule {
    /// Bundle identifier or platform equivalent.
    pub app_id: String,
    /// Display name.
    pub name: String,
}

/// Weekly working time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkHours {
    /// ISO weekdays, 1 = Monday … 7 = Sunday.
    pub weekdays: Vec<u8>,
    /// First minute of the day that counts.
    pub start_minute: u16,
    /// First minute that no longer counts; earlier than the start means overnight.
    pub end_minute: u16,
}

impl Default for WorkHours {
    fn default() -> Self {
        Self { weekdays: vec![1, 2, 3, 4, 5], start_minute: 9 * 60, end_minute: 18 * 60 }
    }
}

impl WorkHours {
    /// An overnight shift belongs to the weekday on which it starts.
    pub fn contains(&self, now: &ZonedDateTime) -> bool {
        let minute = now.hour() as u16 * 60 + now.minute() as u16;
        let works = |day: Weekday| self.weekdays.contains(&(day.to_monday_one_offset() as u8));
        let today = now.weekday();
        if self.start_minute <= self.end_minute {
            works(today) && (self.start_minute..self.end_minute).contains(&minute)
        } else {
            (works(today) && minute >= self.start_minute) || (works(today.previous()) && minute < self.end_minute)
        }
    }
}

/// Optional pieces of the island. The assistant is always there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Module {
    /// Events and reminders.
    Today,
    /// Now playing.
    Music,
    /// Focus timer.
    Focus,
    /// Awake sessions and chat presence.
    Presence,
    /// Coding agents.
    Agents,
}

/// The user's preferences. Missing fields load with their defaults.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Keep the display on too, not just the computer.
    pub keep_display_awake: bool,
    /// Span used by the quick toggle.
    pub last_span: AwakeSpan,
    /// Keep chat apps showing the user as available.
    pub presence_enabled: bool,
    /// Idle time before presence is refreshed.
    pub presence_idle_seconds: u32,
    /// Whether `app_rules` apply.
    pub app_rules_enabled: bool,
    /// Apps that keep the computer awake.
    pub app_rules: Vec<AppRule>,
    /// Whether `work_hours` applies.
    pub work_hours_enabled: bool,
    /// When work hours are.
    pub work_hours: WorkHours,
    /// Stay awake while a coding agent is working.
    pub agents_keep_awake: bool,
    /// What to call the user; empty when not given. Never leaves the computer.
    pub name: String,
    /// Pieces the user keeps on the island.
    pub modules: Vec<Module>,
    /// Greet the user with the day ahead, once a day.
    pub daily_brief: bool,
    /// Play a sound with news.
    pub sounds: bool,
    /// Session lengths offered on the island, in minutes.
    pub span_minutes: Vec<u32>,
    /// Minute of the day offered as "until".
    pub until_minute: u16,
    /// Minutes added to a session that is about to end.
    pub extend_minutes: u32,
    /// Whether the awake shortcut works.
    pub awake_shortcut: bool,
    /// Whether the microphone shortcut works.
    pub microphone_shortcut: bool,
    /// Show the progress of downloads.
    pub shows_downloads: bool,
    /// Look for new versions once a day. Off until the user asks.
    pub checks_updates: bool,
    /// Whether holding the right option key listens too.
    pub talk_with_right_option: bool,
    /// Who answers what the built-in commands do not cover.
    pub brain: BrainSettings,
    /// How answers sound.
    pub speech: SpeechSettings,
    /// Whether copied texts are remembered until the app closes.
    pub keeps_clips: bool,
    /// Discord application that connects to the user's Discord; empty when not connected.
    pub discord_app_id: String,
    /// Whether the words of each song are looked up on the internet.
    pub shows_lyrics: bool,
    /// Whether to follow the studio app on this computer.
    pub follows_studio: bool,
    /// Local port on which the studio app listens.
    pub studio_port: u16,
    /// Twitch channel whose chat is shown; empty when there is none.
    pub chat_channel: String,
    /// Tint of the open island.
    pub theme: Theme,
    /// Small views on the desktop.
    pub widgets: Vec<Widget>,
    /// What covers the desktop.
    pub wallpaper: Wallpaper,
    /// Music from Spotify kept at hand.
    pub saved_music: Vec<SavedMusic>,
    /// Where the user wants to know the weather; none until they say it, and then nothing is asked.
    pub town: Option<Town>,
}

impl Settings {
    /// Lengths of a session offered to the user.
    pub fn spans(&self) -> Vec<AwakeSpan> {
        let mut minutes = self.span_minutes.clone();
        minutes.sort_unstable();
        let timed = minutes.into_iter().map(AwakeSpan::Minutes);
        [AwakeSpan::Indefinite].into_iter().chain(timed).chain([AwakeSpan::UntilMinute(self.until_minute)]).collect()
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            keep_display_awake: true,
            last_span: AwakeSpan::Indefinite,
            presence_enabled: false,
            presence_idle_seconds: 120,
            app_rules_enabled: false,
            app_rules: Vec::new(),
            work_hours_enabled: false,
            work_hours: WorkHours::default(),
            agents_keep_awake: true,
            name: String::new(),
            modules: vec![Module::Today, Module::Music, Module::Focus, Module::Presence, Module::Agents],
            daily_brief: true,
            sounds: true,
            span_minutes: vec![30, 60, 120],
            until_minute: 18 * 60,
            extend_minutes: 15,
            awake_shortcut: true,
            microphone_shortcut: true,
            shows_downloads: true,
            checks_updates: false,
            talk_with_right_option: false,
            brain: BrainSettings::default(),
            speech: SpeechSettings::default(),
            keeps_clips: false,
            discord_app_id: String::new(),
            shows_lyrics: false,
            follows_studio: false,
            studio_port: 4455,
            chat_channel: String::new(),
            theme: Theme::default(),
            widgets: Vec::new(),
            wallpaper: Wallpaper::default(),
            saved_music: Vec::new(),
            town: None,
        }
    }
}
