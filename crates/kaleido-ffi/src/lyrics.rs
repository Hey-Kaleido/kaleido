//! Words of songs exposed to the native apps.
use kaleido_application::{LyricsError, LyricsSource};
use kaleido_domain::{Lyrics, NowPlaying, SongQuery};
use kaleido_lyrics::Lrclib;

/// Why the words could not be looked up.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum LyricsFailure {
    /// Too many questions; wait before asking again.
    #[error("busy")]
    Busy,
    /// The service could not be reached.
    #[error("unreachable")]
    Unreachable,
}

/// Whether what plays is a song that can be looked up.
#[uniffi::export]
pub fn has_lyrics_query(media: NowPlaying) -> bool {
    SongQuery::new(&media).is_some()
}

/// Looks up the words of what plays. Sends its title, artist and length. None when there are none.
#[uniffi::export(async_runtime = "tokio")]
pub async fn find_lyrics(media: NowPlaying) -> Result<Option<Lyrics>, LyricsFailure> {
    let Some(song) = SongQuery::new(&media) else { return Ok(None) };
    Lrclib::default().find(&song).await.map_err(|error| match error {
        LyricsError::Busy => LyricsFailure::Busy,
        LyricsError::Unreachable => LyricsFailure::Unreachable,
    })
}

/// Index of the line sung at a position; none before the first one or without times.
#[uniffi::export]
pub fn lyric_line(lyrics: &Lyrics, position: f64) -> Option<u32> {
    lyrics.line_at(position).and_then(|index| u32::try_from(index).ok())
}
