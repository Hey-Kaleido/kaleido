//! Words of the song that plays, line by line.
use crate::{MediaKind, NowPlaying};

const LONGEST_SONG: f64 = 3600.0;

/// One line of a song.
#[derive(Debug, Clone, PartialEq)]
pub struct LyricLine {
    /// Second at which it is sung; zero when the song has no times.
    pub at: f64,
    /// The words; empty while only instruments play.
    pub text: String,
}

/// The words of a whole song.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Lyrics {
    /// Lines in the order they are sung.
    pub lines: Vec<LyricLine>,
    /// Whether the lines can follow the music.
    pub is_timed: bool,
}

/// What identifies a song. Nothing else about the user is needed to find its words.
#[derive(Debug, Clone, PartialEq)]
pub struct SongQuery {
    /// Name of the song.
    pub title: String,
    /// Who sings it.
    pub artist: String,
    /// Length in seconds.
    pub duration: f64,
}

impl SongQuery {
    /// None for web pages, whose titles say what the user watches, and for anything too vague to look up.
    pub fn new(media: &NowPlaying) -> Option<Self> {
        let reading = &media.reading;
        let is_song = media.kind == MediaKind::Player && !reading.artist.is_empty() && (1.0..=LONGEST_SONG).contains(&reading.duration);
        is_song.then(|| Self { title: reading.title.clone(), artist: reading.artist.clone(), duration: reading.duration })
    }
}

impl Lyrics {
    /// Reads lines such as `[01:02.50] words`. A line may carry several times; notes about the file are skipped.
    pub fn timed(text: &str) -> Option<Self> {
        let offset = text.lines().find_map(|line| line.trim().strip_prefix("[offset:")?.strip_suffix(']')?.trim().parse::<f64>().ok()).unwrap_or(0.0);
        let mut lines = Vec::new();
        for line in text.lines() {
            let (mut rest, mut times) = (line.trim(), Vec::new());
            while let Some((mark, after)) = rest.strip_prefix('[').and_then(|rest| rest.split_once(']')) {
                let Some(at) = seconds(mark) else { break };
                times.push(at);
                rest = after.trim_start();
            }
            // A positive offset makes the words come earlier.
            lines.extend(times.into_iter().map(|at| LyricLine { at: (at - offset / 1000.0).max(0.0), text: rest.trim().into() }));
        }
        lines.sort_by(|one, two| one.at.total_cmp(&two.at));
        lines.iter().any(|line| !line.text.is_empty()).then_some(Self { lines, is_timed: true })
    }

    /// Reads words without times.
    pub fn plain(text: &str) -> Option<Self> {
        let lines: Vec<_> = text.trim().lines().map(|line| LyricLine { at: 0.0, text: line.trim().into() }).collect();
        (!lines.is_empty()).then_some(Self { lines, is_timed: false })
    }

    /// The line sung at a position; none before the first one or without times.
    pub fn line_at(&self, position: f64) -> Option<usize> {
        if self.is_timed { self.lines.partition_point(|line| line.at <= position).checked_sub(1) } else { None }
    }
}

fn seconds(mark: &str) -> Option<f64> {
    let (minutes, seconds) = mark.split_once(':')?;
    let (minutes, seconds) = (minutes.trim().parse::<u32>().ok()?, seconds.replace(':', ".").parse::<f64>().ok()?);
    (0.0..60.0).contains(&seconds).then(|| f64::from(minutes) * 60.0 + seconds)
}
