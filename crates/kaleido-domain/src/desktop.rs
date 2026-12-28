//! What Kaleido draws on the desktop: widgets and the wallpaper.
use serde::{Deserialize, Serialize};

const GAP: i32 = 16;
const UNIT: i32 = 160;

/// A small view that stays on the desktop.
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

impl WidgetKind {
    /// Every widget, in the order they are offered.
    pub const ALL: [Self; 7] = [Self::Clock, Self::Day, Self::Music, Self::Focus, Self::Load, Self::Week, Self::Weather];

    /// Width and height in points.
    pub fn size(self) -> (i32, i32) {
        match self {
            Self::Clock | Self::Focus | Self::Load => (UNIT, UNIT),
            Self::Day | Self::Music | Self::Week | Self::Weather => (UNIT * 2 + GAP, UNIT),
        }
    }
}

/// A widget and its place, measured from the top left corner of the free area of the main screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Widget {
    /// What it shows.
    pub kind: WidgetKind,
    /// Distance from the left.
    pub x: i32,
    /// Distance from the top.
    pub y: i32,
}

impl Widget {
    fn overlaps(self, other: Self) -> bool {
        let ((width, height), (other_width, other_height)) = (self.kind.size(), other.kind.size());
        self.x < other.x + other_width && other.x < self.x + width && self.y < other.y + other_height && other.y < self.y + height
    }

    /// Lined up with the others and inside the area.
    fn snapped(self, area: (i32, i32)) -> Self {
        let (width, height) = self.kind.size();
        let fit = |value: i32, size: i32, room: i32| {
            let step = (value as f64 / f64::from(GAP)).round() as i32 * GAP;
            step.clamp(GAP, (room - size - GAP).max(GAP))
        };
        Self { x: fit(self.x, width, area.0), y: fit(self.y, height, area.1), ..self }
    }
}

/// Adds or removes a widget. A new one takes the first free place, column by column.
pub fn with_widget(widgets: &[Widget], kind: WidgetKind, on: bool, area: (i32, i32)) -> Vec<Widget> {
    let has = widgets.iter().any(|widget| widget.kind == kind);
    let mut next: Vec<_> = widgets.iter().copied().filter(|widget| on || widget.kind != kind).collect();
    if on && !has {
        next.push(free_place(widgets, Widget { kind, x: GAP, y: GAP }, area));
    }
    next
}

/// Moves a widget near a point. It returns to where it was when another one is there.
pub fn move_widget(widgets: &[Widget], kind: WidgetKind, x: i32, y: i32, area: (i32, i32)) -> Vec<Widget> {
    let wanted = Widget { kind, x, y }.snapped(area);
    let is_free = !widgets.iter().any(|other| other.kind != kind && other.overlaps(wanted));
    widgets.iter().map(|widget| if widget.kind == kind && is_free { wanted } else { *widget }).collect()
}

fn free_place(widgets: &[Widget], widget: Widget, area: (i32, i32)) -> Widget {
    let step = (UNIT + GAP) as usize;
    let (width, height) = widget.kind.size();
    let columns = (GAP..=(area.0 - width - GAP).max(GAP)).step_by(step);
    let rows = (GAP..=(area.1 - height - GAP).max(GAP)).step_by(step);
    let mut places = columns.flat_map(|x| rows.clone().map(move |y| Widget { x, y, ..widget }));
    places.find(|place| !widgets.iter().any(|other| other.overlaps(*place))).unwrap_or(widget)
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
