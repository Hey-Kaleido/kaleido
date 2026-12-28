//! What Kaleido puts on the desktop: widgets and the wallpaper.
use serde::{Deserialize, Serialize};

/// A small view that stays on the desktop. Where it goes is up to the user and the system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WidgetKind {
    /// Time and date.
    Clock,
    /// Events and reminders of today.
    Day,
    /// What is playing.
    Music,
    /// The focus timer.
    Focus,
    /// Processor, graphics and memory.
    Load,
    /// What got done this week.
    Week,
    /// The weather of the user's town.
    Weather,
}

/// What covers the desktop, below its icons. The wallpaper of the system is never changed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Wallpaper {
    /// The one the system has.
    #[default]
    System,
    /// Slow lights with the color of the theme.
    Lights,
    /// A picture of the user.
    Picture(String),
    /// A silent video of the user, over and over.
    Movie(String),
}

impl Wallpaper {
    /// Reads the kind of a file by its extension; none when it cannot be shown.
    pub fn from_file(path: &str) -> Option<Self> {
        let extension = path.rsplit_once('.')?.1.to_lowercase();
        match extension.as_str() {
            "jpg" | "jpeg" | "png" | "heic" | "heif" | "webp" | "tif" | "tiff" => Some(Self::Picture(path.into())),
            "mp4" | "mov" | "m4v" => Some(Self::Movie(path.into())),
            _ => None,
        }
    }
}

/// What surrounds the wallpaper.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WallpaperMoment {
    /// Whether windows hide it all.
    pub is_covered: bool,
    /// Whether the computer is saving battery.
    pub saves_power: bool,
    /// Whether the user asked for less motion.
    pub reduces_motion: bool,
}

/// Whether the wallpaper may move now. Nobody pays with battery for what they cannot see.
pub fn wallpaper_moves(moment: WallpaperMoment) -> bool {
    !moment.is_covered && !moment.saves_power && !moment.reduces_motion
}
