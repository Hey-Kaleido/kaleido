//! Rules of the desktop exposed to the native apps.
use kaleido_domain::{Wallpaper, WallpaperMoment, Widget, WidgetKind};

/// Width and height in points.
#[derive(Debug, Clone, Copy, uniffi::Record)]
pub struct DesktopSize {
    /// From left to right.
    pub width: i32,
    /// From top to bottom.
    pub height: i32,
}

/// Every widget, in the order they are offered.
#[uniffi::export]
pub fn all_widgets() -> Vec<WidgetKind> {
    WidgetKind::ALL.into()
}

/// How big a widget is.
#[uniffi::export]
pub fn widget_size(kind: WidgetKind) -> DesktopSize {
    let (width, height) = kind.size();
    DesktopSize { width, height }
}

/// Adds or removes a widget. A new one takes the first free place.
#[uniffi::export]
pub fn with_widget(widgets: Vec<Widget>, kind: WidgetKind, on: bool, area: DesktopSize) -> Vec<Widget> {
    kaleido_domain::with_widget(&widgets, kind, on, (area.width, area.height))
}

/// Moves a widget near a point, lined up with the others and never over them.
#[uniffi::export]
pub fn move_widget(widgets: Vec<Widget>, kind: WidgetKind, x: i32, y: i32, area: DesktopSize) -> Vec<Widget> {
    kaleido_domain::move_widget(&widgets, kind, x, y, (area.width, area.height))
}

/// Reads a picture or a video by its extension; none when it cannot be shown.
#[uniffi::export]
pub fn wallpaper_from_file(path: String) -> Option<Wallpaper> {
    Wallpaper::from_file(&path)
}

/// Whether the wallpaper may move now.
#[uniffi::export]
pub fn wallpaper_moves(moment: WallpaperMoment) -> bool {
    kaleido_domain::wallpaper_moves(moment)
}
