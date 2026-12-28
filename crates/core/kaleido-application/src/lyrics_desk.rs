//! When to look up the words of a song, and what is known about it.
use jiff::Timestamp;
use kaleido_domain::{Lyrics, NowPlaying, SongQuery};
use std::collections::HashMap;

const MOST_KNOWN: usize = 40;
const PAUSE_SECONDS: i64 = 30;

/// What is known about the current song.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum LyricsState {
    /// Not looked up yet.
    #[default]
    Idle,
    /// Asking.
    Searching,
    /// Here they are.
    Found {
        /// The words.
        lyrics: Lyrics,
    },
    /// Nobody has written them down.
    Missing,
    /// The service did not answer.
    Failed,
}

/// Remembers songs so each one is looked up once.
#[derive(Debug, Default)]
pub struct LyricsDesk {
    song: Option<String>,
    state: LyricsState,
    known: HashMap<String, LyricsState>,
    wait_until: Option<Timestamp>,
}

fn key(media: &NowPlaying) -> String {
    format!("{}\n{}", media.reading.artist, media.reading.title)
}

impl LyricsDesk {
    /// What is known about the current song.
    pub fn state(&self) -> &LyricsState {
        &self.state
    }

    /// Follows the player. True when the words must be looked up now; `is_wanted` means that the user agreed and is looking.
    pub fn follow(&mut self, media: Option<&NowPlaying>, is_wanted: bool, now: Timestamp) -> bool {
        let song = media.map(key);
        if song != self.song {
            self.state = song.as_ref().and_then(|song| self.known.get(song)).cloned().unwrap_or_default();
            self.song = song;
        }
        let can_search = media.is_some_and(|media| SongQuery::new(media).is_some());
        let is_due = is_wanted && can_search && self.state == LyricsState::Idle && self.wait_until.is_none_or(|at| at <= now);
        if is_due {
            self.state = LyricsState::Searching;
        }
        is_due
    }

    /// Keeps the result of a search. It is shown only if the song still plays.
    pub fn found(&mut self, media: &NowPlaying, state: LyricsState, now: Timestamp) {
        let song = key(media);
        if state == LyricsState::Failed {
            self.wait_until = Timestamp::from_second(now.as_second() + PAUSE_SECONDS).ok();
        } else {
            if self.known.len() >= MOST_KNOWN {
                self.known.clear();
            }
            self.known.insert(song.clone(), state.clone());
        }
        if self.song.as_ref() == Some(&song) {
            self.state = state;
        }
    }

    /// Asks again after a failure, once the service has had some rest.
    pub fn retry(&mut self) {
        if self.state == LyricsState::Failed {
            self.state = LyricsState::Idle;
        }
    }

    /// The user said no.
    pub fn forget(&mut self) {
        self.state = LyricsState::Idle;
        self.known.clear();
    }
}
