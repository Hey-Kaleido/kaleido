//! Music kept at hand, exposed to the native apps.
use kaleido_application::{MusicLookup, MusicLookupError};
use kaleido_domain::{MusicPlace, MusicService, SavedMusic};
use kaleido_music::SpotifyPages;

/// Why something from Spotify could not be looked up.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum MusicLookupFailure {
    /// Spotify does not know it, or it is private.
    #[error("missing")]
    Missing,
    /// The service could not be reached.
    #[error("unreachable")]
    Unreachable,
}

/// The Spotify name in a link. None for anything else.
#[uniffi::export]
pub fn spotify_uri(text: &str) -> Option<String> {
    kaleido_domain::spotify_uri(text)
}

/// Looks up the title and the picture. Sends only the public address.
#[uniffi::export(async_runtime = "tokio")]
pub async fn look_up_music(uri: String) -> Result<SavedMusic, MusicLookupFailure> {
    SpotifyPages::default().find(&uri).await.map_err(|error| match error {
        MusicLookupError::Missing => MusicLookupFailure::Missing,
        MusicLookupError::Unreachable => MusicLookupFailure::Unreachable,
    })
}

/// Index of the title the user means, the closest first.
#[uniffi::export]
pub fn pick_title(wanted: &str, titles: &[String]) -> Option<u32> {
    kaleido_domain::pick_title(wanted, titles)
}

/// Index of the open tab the user means. Both lists have one entry for each tab.
#[uniffi::export]
pub fn pick_tab(wanted: &str, titles: Vec<String>, addresses: Vec<String>) -> Option<u32> {
    let tabs: Vec<_> = titles.into_iter().zip(addresses).collect();
    kaleido_domain::pick_tab(wanted, &tabs)
}

#[uniffi::remote(Enum)]
pub enum MusicPlace {
    Saved,
    Playlists,
    Songs,
}

/// Where to look for a name, in order.
#[uniffi::export]
pub fn music_places(service: Option<MusicService>) -> Vec<MusicPlace> {
    kaleido_domain::music_places(service).to_vec()
}

/// Puts something first among what the user keeps, once.
#[uniffi::export]
pub fn keep_music(music: SavedMusic, saved: Vec<SavedMusic>) -> Vec<SavedMusic> {
    kaleido_domain::keep_music(music, saved)
}

/// Indexes of the titles that contain the text, whatever its case and accents. All of them when there is no text.
#[uniffi::export]
pub fn matching_titles(text: &str, titles: &[String]) -> Vec<u32> {
    kaleido_domain::matching_titles(text, titles)
}
