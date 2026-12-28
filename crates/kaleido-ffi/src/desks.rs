//! Small state machines exposed to the native apps, which carry out what they decide.
use jiff::Timestamp;
use kaleido_application::{Link, LinkState, LyricsDesk, LyricsState, Shelf, VolumeDesk};
use kaleido_domain::{Lyrics, NowPlaying};
use std::{collections::HashMap, sync::{Mutex, MutexGuard, PoisonError}};

pub(crate) fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}

#[uniffi::remote(Enum)]
pub enum LinkState {
    Off,
    Connecting,
    On,
    Failed,
}

/// Decides when to connect with something outside, and which of its answers are late.
#[derive(uniffi::Object)]
pub struct LinkKeeper(Mutex<Link>);

#[uniffi::export]
impl LinkKeeper {
    /// Waits `pause` seconds between attempts.
    #[uniffi::constructor]
    pub fn new(pause: u32) -> Self {
        Self(Mutex::new(Link::new(pause)))
    }

    /// State of the connection.
    pub fn state(&self) -> LinkState {
        lock(&self.0).state()
    }

    /// Whether to connect without being asked.
    pub fn is_due(&self) -> bool {
        lock(&self.0).is_due(Timestamp::now())
    }

    /// Starts an attempt and returns its number; none while there is one.
    pub fn begin(&self) -> Option<u64> {
        lock(&self.0).begin(Timestamp::now())
    }

    /// Whether news from this attempt still matters.
    pub fn takes(&self, attempt: u64) -> bool {
        lock(&self.0).takes(attempt)
    }

    /// The other side answered. False when it came too late.
    pub fn opened(&self, attempt: u64) -> bool {
        lock(&self.0).opened(attempt)
    }

    /// It could not connect. An expected failure is tried again in silence. False when it came too late.
    pub fn failed(&self, attempt: u64, is_expected: bool) -> bool {
        lock(&self.0).failed(attempt, is_expected)
    }

    /// It cannot even be tried until the user does something.
    pub fn refuse(&self) {
        lock(&self.0).refuse();
    }

    /// The other side hung up. False when it came too late.
    pub fn closed(&self, attempt: u64) -> bool {
        lock(&self.0).closed(attempt, Timestamp::now())
    }

    /// The user left. Whatever was on its way is ignored.
    pub fn leave(&self) {
        lock(&self.0).leave();
    }

    /// The user wants another try now.
    pub fn retry(&self) {
        lock(&self.0).retry();
    }
}

#[uniffi::remote(Enum)]
pub enum LyricsState {
    Idle,
    Searching,
    Found {
        lyrics: Lyrics,
    },
    Missing,
    Failed,
}

/// Decides when to look up the words of a song, and remembers them.
#[derive(Default, uniffi::Object)]
pub struct LyricsKeeper(Mutex<LyricsDesk>);

#[uniffi::export]
impl LyricsKeeper {
    /// Knows no song yet.
    #[uniffi::constructor]
    pub fn new() -> Self {
        Self::default()
    }

    /// What is known about the current song.
    pub fn state(&self) -> LyricsState {
        lock(&self.0).state().clone()
    }

    /// Follows the player. True when the words must be looked up now; `is_wanted` means that the user agreed and is looking.
    pub fn follow(&self, media: Option<NowPlaying>, is_wanted: bool) -> bool {
        lock(&self.0).follow(media.as_ref(), is_wanted, Timestamp::now())
    }

    /// Keeps the result of a search. It is shown only if the song still plays.
    pub fn found(&self, media: &NowPlaying, state: LyricsState) {
        lock(&self.0).found(media, state, Timestamp::now());
    }

    /// Asks again after a failure, once the service has had some rest.
    pub fn retry(&self) {
        lock(&self.0).retry();
    }

    /// The user said no.
    pub fn forget(&self) {
        lock(&self.0).forget();
    }
}

/// Volumes the user changed. While one change is being made only the last one waits.
#[derive(Default, uniffi::Object)]
pub struct VolumeKeeper(Mutex<VolumeDesk>);

#[uniffi::export]
impl VolumeKeeper {
    /// Every app sounds as usual.
    #[uniffi::constructor]
    pub fn new() -> Self {
        Self::default()
    }

    /// Only the apps with a changed volume, from 0 to 100.
    pub fn volumes(&self) -> HashMap<String, u8> {
        lock(&self.0).volumes().clone()
    }

    /// Which of the `known` apps stay on the list after they stop sounding: those with a changed volume.
    pub fn silent(&self, playing: &[String], known: &[String]) -> Vec<String> {
        lock(&self.0).silent(playing, known)
    }

    /// The user wants another volume. True when it can be made now.
    pub fn set(&self, app: String, percent: u8) -> bool {
        lock(&self.0).set(app, percent)
    }

    /// A change was made. Returns the one that waited, if the user moved on meanwhile.
    pub fn made(&self, app: &str, percent: u8) -> Option<u8> {
        lock(&self.0).made(app, percent)
    }

    /// A change could not be made: the app sounds as before.
    pub fn failed(&self, app: &str) {
        lock(&self.0).failed(app);
    }
}

/// Files left on the island for a moment.
#[derive(Default, uniffi::Object)]
pub struct ShelfKeeper(Mutex<Shelf>);

#[uniffi::export]
impl ShelfKeeper {
    /// Holds nothing yet.
    #[uniffi::constructor]
    pub fn new() -> Self {
        Self::default()
    }

    /// Paths of the files, newest first.
    pub fn files(&self) -> Vec<String> {
        lock(&self.0).files().to_vec()
    }

    /// Puts files first, once each.
    pub fn add(&self, new: Vec<String>) {
        lock(&self.0).add(new);
    }

    /// Takes off every file that is not in the list.
    pub fn keep(&self, present: Vec<String>) {
        lock(&self.0).keep(&present);
    }
}
