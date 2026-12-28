use crate::{AwakeSpan, Browser, BrowserAction, CallAction, MusicService, StudioAction, SystemTool, Theme, VolumeChange, WidgetKind};
use jiff::Timestamp;

/// A moment the user named.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct When {
    /// The resolved instant.
    pub at: Timestamp,
    /// False when the user named a day but no hour.
    pub has_time: bool,
}

/// Playback controls that can be spoken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicAction {
    /// Start or resume.
    Play,
    /// Pause.
    Pause,
    /// Skip forward.
    Next,
    /// Go back.
    Previous,
    /// Play in random order.
    Shuffle,
    /// Play in order.
    InOrder,
    /// Start again when the list ends.
    Repeat,
    /// Stop when the list ends.
    PlayOnce,
    /// Mark the song that plays as a favorite.
    Favorite,
}

/// What a request still lacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissingDetail {
    /// What it is about.
    Title,
    /// When it happens.
    Time,
}

/// How often something happens again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Repeat {
    /// Every day.
    Daily,
    /// Several days of every week.
    Days {
        /// ISO weekdays in order, 1 = Monday … 7 = Sunday.
        days: Vec<u8>,
    },
    /// The same day of every week.
    Weekly,
    /// The same day of every month.
    Monthly,
}

/// Counting stops here.
pub const HIGHEST_COUNT: u32 = 1_000_000_000;

const PATIENCE: u32 = 100;
const TASTE: u32 = 10;

/// The beginning of a count too long to say whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountTaste {
    /// The first numbers, in order.
    pub numbers: Vec<u32>,
    /// How long the whole count would take, at one number per second.
    pub seconds: u32,
}

/// What to say instead of a count nobody would sit through. None when it can be said whole.
pub fn count_taste(from: u32, to: u32) -> Option<CountTaste> {
    let last = last_counted(from, to);
    let numbers = if from < to { (from..=last).collect() } else { (last..=from).rev().collect() };
    (last != to).then(|| CountTaste { numbers, seconds: from.abs_diff(to) })
}

/// The last number to say out loud. A count nobody would sit through stops after a taste of it.
pub fn last_counted(from: u32, to: u32) -> u32 {
    if from.abs_diff(to) <= PATIENCE {
        to
    } else if from < to {
        from + (TASTE - 1)
    } else {
        from - (TASTE - 1)
    }
}

/// What the user asked for, before anything is executed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Save a reminder.
    CreateReminder {
        /// What to remember.
        title: String,
        /// When it is due, if ever.
        when: Option<When>,
        /// How often it comes back, if it does. Then `when` is the first time.
        repeats: Option<Repeat>,
    },
    /// Add an event to the calendar.
    CreateEvent {
        /// Name of the event.
        title: String,
        /// When it starts.
        start: Timestamp,
        /// When it ends.
        end: Timestamp,
        /// How often it comes back, if it does. Then `start` is the first time.
        repeats: Option<Repeat>,
    },
    /// Keep the computer awake.
    StartAwake {
        /// For how long.
        span: AwakeSpan,
    },
    /// Let the computer sleep.
    StopAwake,
    /// Start a countdown.
    StartTimer {
        /// Length in minutes.
        minutes: u32,
    },
    /// Cancel the countdown.
    StopTimer,
    /// Control playback.
    Music {
        /// What to do.
        action: MusicAction,
        /// Which app; none for the one that plays.
        service: Option<MusicService>,
    },
    /// Tell the name of the song that plays.
    NameSong,
    /// Use the web browser.
    Browser {
        /// What to do.
        action: BrowserAction,
        /// Which one; none for the one in use.
        browser: Option<Browser>,
    },
    /// Play a song, an artist, an album or a playlist.
    PlayMusic {
        /// Name as the user said it.
        query: String,
        /// Where to look; none when the user did not say.
        service: Option<MusicService>,
    },
    /// Act on the voice call the user is in.
    Call {
        /// What to do.
        action: CallAction,
    },
    /// Use the studio app.
    Studio {
        /// What to do.
        action: StudioAction,
    },
    /// Show the words of the song that plays.
    ShowLyrics,
    /// Change how loud one app is.
    SetAppVolume {
        /// Name as the user said it.
        name: String,
        /// How much.
        change: VolumeChange,
    },
    /// Show the volume of each app.
    ShowMixer,
    /// Show or hide the chat of the user's stream.
    ShowChat {
        /// True to show it.
        on: bool,
    },
    /// Change how the island looks.
    SetTheme {
        /// The new look.
        theme: Theme,
    },
    /// Show the quick controls.
    ShowControls,
    /// Show or hide a widget on the desktop.
    SetWidget {
        /// Which one.
        kind: WidgetKind,
        /// True to show it.
        on: bool,
    },
    /// Choose widgets and the wallpaper.
    ShowDesktop,
    /// Show what was copied lately.
    ShowClips,
    /// Count out loud, up or down. A very long count is only started: see [`last_counted`].
    Count {
        /// First number.
        from: u32,
        /// Last number.
        to: u32,
    },
    /// Show today's agenda.
    ShowDay,
    /// Tell the weather of the user's town, now and tomorrow.
    ShowWeather,
    /// Use the operating system.
    System {
        /// What to do.
        tool: SystemTool,
    },
    /// Show a result worked out here.
    Show {
        /// The result.
        text: String,
    },
    /// Ask the model about the text the user copied.
    AskAboutClipboard,
    /// List what can be asked for.
    Help,
    /// Understood, but a detail is missing.
    Incomplete {
        /// The detail to ask for.
        missing: MissingDetail,
    },
    /// Not understood.
    Unknown,
}

impl Command {
    /// Anything that writes to the user's data waits for an explicit yes.
    pub fn needs_confirmation(&self) -> bool {
        match self {
            Self::CreateReminder { .. } | Self::CreateEvent { .. } => true,
            Self::Browser { action, .. } => action.needs_confirmation(),
            Self::Studio { action } => action.needs_confirmation(),
            Self::System { tool } => tool.needs_confirmation(),
            _ => false,
        }
    }
}
