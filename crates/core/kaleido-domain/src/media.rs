/// Starts of the identifiers of browsers: macOS, Windows and Linux.
const BROWSERS: [&str; 24] = [
    "com.apple.Safari",
    "com.google.Chrome",
    "org.mozilla.firefox",
    "com.microsoft.edgemac",
    "com.brave.Browser",
    "company.thebrowser",
    "com.vivaldi.Vivaldi",
    "com.operasoftware.Opera",
    "app.zen-browser",
    "org.chromium.Chromium",
    "MSEdge",
    "Chrome",
    "Firefox",
    "308046B0AF4A39CB",
    "Brave",
    "Opera",
    "Vivaldi",
    "org.mpris.MediaPlayer2.firefox",
    "org.mpris.MediaPlayer2.chromium",
    "org.mpris.MediaPlayer2.chrome",
    "org.mpris.MediaPlayer2.brave",
    "org.mpris.MediaPlayer2.edge",
    "org.mpris.MediaPlayer2.vivaldi",
    "org.mpris.MediaPlayer2.opera",
];

/// Where the sound comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    /// A web page, such as a YouTube video.
    Browser,
    /// A media application.
    Player,
}

/// What the operating system says is playing, as received.
#[derive(Debug, Clone, PartialEq)]
pub struct MediaReading {
    /// Identifier of the application that plays.
    pub app_id: String,
    /// Song or video name.
    pub title: String,
    /// Artist or channel.
    pub artist: String,
    /// False while paused.
    pub is_playing: bool,
    /// Length in seconds; zero when unknown.
    pub duration: f64,
    /// Position in seconds when it was measured.
    pub position: f64,
    /// Unix time of the measurement, in seconds.
    pub measured_at: f64,
}

/// A clean reading, ready to show.
#[derive(Debug, Clone, PartialEq)]
pub struct NowPlaying {
    /// Where it comes from.
    pub kind: MediaKind,
    /// The cleaned reading.
    pub reading: MediaReading,
}

impl NowPlaying {
    /// Cleans a reading; none when there is no title to show.
    pub fn new(reading: MediaReading) -> Option<Self> {
        let title = clean(&reading.title, " - YouTube");
        if title.is_empty() {
            return None;
        }
        let kind = if BROWSERS.iter().any(|id| reading.app_id.starts_with(id)) { MediaKind::Browser } else { MediaKind::Player };
        let artist = clean(&reading.artist, " - Topic");
        let (duration, position) = (seconds(reading.duration), seconds(reading.position));
        Some(Self { kind, reading: MediaReading { title, artist, duration, position, ..reading } })
    }

    /// Extrapolates the position so nobody has to poll the player.
    pub fn position_at(&self, unix_seconds: f64) -> f64 {
        let MediaReading { is_playing, duration, position, measured_at, .. } = self.reading;
        let live = if is_playing { position + (unix_seconds - measured_at).max(0.0) } else { position };
        if duration > 0.0 { live.min(duration) } else { live }
    }
}

/// Picks the most relevant media when more than one app reports playback.
///
/// Playing media always wins over paused media; dedicated players beat browsers; ties go to the freshest reading.
pub fn pick_media(readings: impl IntoIterator<Item = MediaReading>) -> Option<NowPlaying> {
    readings.into_iter().filter_map(NowPlaying::new).max_by(|left, right| {
        let rank = |media: &NowPlaying| (media.reading.is_playing, media.kind == MediaKind::Player);
        rank(left).cmp(&rank(right)).then_with(|| left.reading.measured_at.total_cmp(&right.reading.measured_at))
    })
}

fn clean(text: &str, suffix: &str) -> String {
    let text = text.trim();
    text.strip_suffix(suffix).unwrap_or(text).trim().to_owned()
}

fn seconds(value: f64) -> f64 {
    if value.is_finite() { value.max(0.0) } else { 0.0 }
}
