//! Rules of the desktop exposed to the native apps.
use kaleido_domain::{Wallpaper, WallpaperMoment};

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
