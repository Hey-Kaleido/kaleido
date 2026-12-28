//! Music the user keeps at hand, and how a name said out loud finds it.
use crate::apps::{AppMatch, match_app};
use crate::parser::fold;

const KINDS: [&str; 6] = ["playlist", "album", "track", "artist", "show", "episode"];
const ID_LENGTH: usize = 22;

/// An app that plays music by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicService {
    /// Spotify.
    Spotify,
    /// Apple Music and the user's own files.
    AppleMusic,
}

/// Something from Spotify that the user keeps at hand.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SavedMusic {
    /// Name that Spotify gives it: `spotify:playlist:…`.
    pub uri: String,
    /// Its title.
    pub title: String,
    /// Address of its picture; empty when it has none.
    pub cover: String,
}

/// The Spotify name in a link or in the name itself. None for anything else.
pub fn spotify_uri(text: &str) -> Option<String> {
    let text = text.trim();
    let (kind, id) = if let Some(rest) = text.strip_prefix("spotify:") {
        rest.split_once(':')?
    } else {
        let path = text.strip_prefix("https://open.spotify.com/")?.split(['?', '#']).next()?.trim_end_matches('/');
        // Links from some countries start with their language.
        let path = if path.starts_with("intl-") { path.split_once('/')?.1 } else { path };
        path.split_once('/')?
    };
    let is_id = id.len() == ID_LENGTH && id.chars().all(|letter| letter.is_ascii_alphanumeric());
    (KINDS.contains(&kind) && is_id).then(|| format!("spotify:{kind}:{id}"))
}

/// The public page of a Spotify name.
pub fn spotify_page(uri: &str) -> Option<String> {
    let uri = spotify_uri(uri)?;
    Some(format!("https://open.spotify.com/{}", uri.strip_prefix("spotify:")?.replace(':', "/")))
}

/// Index of the title the user means, the closest first.
pub fn pick_title(wanted: &str, titles: &[String]) -> Option<u32> {
    let names: Vec<_> = titles.iter().map(|title| vec![title.clone()]).collect();
    match match_app(wanted, None, &names) {
        AppMatch::App { index } => Some(index),
        AppMatch::Several { indexes } => indexes.first().copied(),
        AppMatch::Default { .. } | AppMatch::Nothing => None,
    }
}

/// Where a name can be found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicPlace {
    /// Links the user keeps at hand.
    Saved,
    /// The user's playlists in Apple Music.
    Playlists,
    /// The user's songs in Apple Music.
    Songs,
}

/// Where to look for a name, in order. What the user keeps goes first, and only Spotify links are kept.
pub fn music_places(service: Option<MusicService>) -> &'static [MusicPlace] {
    match service {
        None => &[MusicPlace::Saved, MusicPlace::Playlists, MusicPlace::Songs],
        Some(MusicService::Spotify) => &[MusicPlace::Saved],
        Some(MusicService::AppleMusic) => &[MusicPlace::Playlists, MusicPlace::Songs],
    }
}

/// Puts something first among what the user keeps, once.
pub fn keep_music(music: SavedMusic, saved: Vec<SavedMusic>) -> Vec<SavedMusic> {
    let uri = music.uri.clone();
    std::iter::once(music).chain(saved.into_iter().filter(|old| old.uri != uri)).collect()
}

/// Indexes of the titles that contain the text, whatever its case and accents. All of them when there is no text.
pub fn matching_titles(text: &str, titles: &[String]) -> Vec<u32> {
    let text = fold(text.trim());
    (0..).zip(titles).filter(|(_, title)| fold(title).contains(&text)).map(|(index, _)| index).collect()
}
