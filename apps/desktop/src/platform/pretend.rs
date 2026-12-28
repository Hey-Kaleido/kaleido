//! Invented data, to look at the app and take its pictures without reading anything of the user.
use crate::ports::{Adapters, Apps, Battery, Clipboard, Copied, Download, Downloads, Loudness, Machine, Named, Player, PlayerOrder, Refusal, Secrets, Sound, Speaker, Switches, TownFinder};
use jiff::{Timestamp, ToSpan, ZonedDateTime, civil::Weekday};
use kaleido_application::WeatherAnswer;
use kaleido_domain::{Appearance, ChatMessage, Forecast, LyricLine, Lyrics, MediaReading, MusicService, Sky, Town, WeatherStep};
use serde_json::{Value, json};
use std::{future::Future, path::PathBuf, pin::Pin, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}};

/// Language of the invented user.
pub const LOCALE: &str = "es-MX";
/// Whether the invented song plays.
pub static PLAYS: AtomicBool = AtomicBool::new(false);
static DOWNLOADS: Mutex<Vec<Download>> = Mutex::new(Vec::new());

/// What the invented browser downloads.
pub fn download(files: Vec<Download>) {
    *DOWNLOADS.lock().unwrap() = files;
}

struct Stage;

/// An app where everything works and nothing happens.
pub fn adapters() -> Adapters {
    let stage = Arc::new(Stage);
    Adapters { player: stage.clone(), sound: stage.clone(), machine: stage.clone(), apps: stage.clone(), clipboard: stage.clone(), secrets: stage.clone(), towns: stage.clone(), speaker: stage.clone(), downloads: stage, home: PathBuf::from("/home/sofia"), pretends: true }
}

impl Player for Stage {
    fn read(&self) -> Option<MediaReading> {
        PLAYS.load(Ordering::Relaxed).then(|| MediaReading {
            app_id: "Música".into(),
            title: "Jardín de vidrio".into(),
            artist: "Marea Norte".into(),
            is_playing: true,
            duration: 204.0,
            position: 71.0,
            measured_at: Timestamp::now().as_second() as f64,
        })
    }
    fn cover(&self) -> Option<Vec<u8>> {
        Some(include_bytes!("sample-cover.svg").into())
    }
    fn send(&self, _order: PlayerOrder, _service: Option<MusicService>) -> Result<(), Refusal> {
        Ok(())
    }
}

impl Sound for Stage {
    fn loudness(&self) -> Option<Loudness> {
        Some(Loudness { level: 0.6, is_muted: false })
    }
    fn set_level(&self, _level: f64) -> Result<(), Refusal> {
        Ok(())
    }
    fn mute(&self, _on: bool) -> Result<(), Refusal> {
        Ok(())
    }
    fn is_microphone_muted(&self) -> Option<bool> {
        Some(false)
    }
    fn mute_microphone(&self, _on: bool) -> Result<(), Refusal> {
        Ok(())
    }
    fn outputs(&self) -> Vec<Named> {
        [("1", "Bocinas"), ("2", "Audífonos")].map(|(id, name)| Named { id: id.into(), name: name.into() }).into()
    }
    fn output(&self) -> Option<String> {
        Some("1".into())
    }
    fn use_output(&self, _id: &str) -> Result<(), Refusal> {
        Ok(())
    }
    fn apps(&self) -> Vec<Named> {
        ["Música", "Podcasts", "Safari"].map(|name| Named { id: name.into(), name: name.into() }).into()
    }
    fn set_app_level(&self, _id: &str, _level: f64) -> Result<(), Refusal> {
        Ok(())
    }
}

impl Machine for Stage {
    fn switches(&self) -> Switches {
        Switches { wifi: Some(true), dark: Some(true) }
    }
    fn set_wifi(&self, _on: bool) -> Result<(), Refusal> {
        Ok(())
    }
    fn set_look(&self, _look: Appearance) -> Result<(), Refusal> {
        Ok(())
    }
    fn open_bluetooth(&self) -> Result<(), Refusal> {
        Ok(())
    }
    fn sleep_display(&self) -> Result<(), Refusal> {
        Ok(())
    }
    fn screenshot(&self) -> Result<(), Refusal> {
        Ok(())
    }
    fn battery(&self) -> Option<Battery> {
        Some(Battery { percent: 80, is_charging: false })
    }
    fn open_terminal(&self, _words: &[String]) -> Result<(), Refusal> {
        Ok(())
    }
    fn opens_at_login(&self) -> bool {
        false
    }
    fn set_opens_at_login(&self, _on: bool) -> Result<(), Refusal> {
        Ok(())
    }
    fn can_nudge(&self) -> bool {
        true
    }
    fn nudge(&self) {}
    fn seconds_since_input(&self) -> f64 {
        0.0
    }
    fn chime(&self) {}
    fn is_covered(&self) -> bool {
        false
    }
    fn front(&self) -> Option<u64> {
        None
    }
    fn bring_front(&self, _window: u64) {}
}

impl Speaker for Stage {
    fn play(&self, _samples: Vec<f32>, _rate: u32) -> Result<(), Refusal> {
        Ok(())
    }
    fn stop(&self) {}
}

impl Apps for Stage {
    fn installed(&self) -> Vec<Named> {
        self.open()
    }
    fn open(&self) -> Vec<Named> {
        ["Teams", "Slack"].map(|name| Named { id: name.into(), name: name.into() }).into()
    }
    fn launch(&self, _id: &str) -> Result<(), Refusal> {
        Ok(())
    }
    fn quit(&self, _id: &str) -> Result<(), Refusal> {
        Ok(())
    }
}

impl Clipboard for Stage {
    fn read(&self) -> Option<Copied> {
        None
    }
    fn write(&self, _text: &str) -> Result<(), Refusal> {
        Ok(())
    }
    fn knows_secrets(&self) -> bool {
        true
    }
}

impl Secrets for Stage {
    fn read(&self, _name: &str) -> Option<String> {
        None
    }
    fn save(&self, _name: &str, _secret: &str) -> Result<(), Refusal> {
        Ok(())
    }
    fn erase(&self, _name: &str) -> Result<(), Refusal> {
        Ok(())
    }
}

impl TownFinder for Stage {
    fn find(&self, name: String) -> Pin<Box<dyn Future<Output = Result<Vec<Town>, Refusal>> + Send>> {
        Box::pin(async move { Ok(Town::new(&name, 0.0, 0.0).into_iter().collect()) })
    }
}

impl Downloads for Stage {
    fn read(&self) -> Vec<Download> {
        DOWNLOADS.lock().unwrap().clone()
    }
}

/// An invented song.
pub fn lyrics() -> Lyrics {
    let lines = [
        (52.0, "La mañana se apoya en la ventana".into()),
        (60.0, "Cada hoja está hecha de luz".into()),
        (68.0, "Camina conmigo por el jardín de vidrio".into()),
        (90.0, "Nada aquí se rompe esta noche".into()),
        (100.0, "Solo colores, solo lluvia".into()),
    ];
    Lyrics { lines: lines.map(|(at, text)| LyricLine { at, text }).into(), is_timed: true }
}

/// An invented sky.
pub fn weather() -> WeatherAnswer {
    const SKIES: [Sky; 7] = [Sky::PartlyCloudy, Sky::Clear, Sky::PartlyCloudy, Sky::Cloudy, Sky::LightRain, Sky::Rain, Sky::Cloudy];
    let start = Timestamp::now().as_second() / 3600 * 3600;
    let step = |hour: i64| WeatherStep {
        at: Timestamp::from_second(start + hour * 3600).unwrap_or_default(),
        sky: SKIES[hour as usize % SKIES.len()],
        is_night: (11..=21).contains(&hour),
        celsius: 21.0 + 6.0 * (hour as f64 / 24.0 * std::f64::consts::TAU).sin(),
    };
    WeatherAnswer { forecast: Some(Forecast { steps: (0..48).map(step).collect() }), stamp: None, expires: None }
}

/// Preferences of the invented user.
pub fn settings() -> Value {
    json!({
        "name": "Sofía", "sounds": false, "daily_brief": false, "awake_shortcut": false, "microphone_shortcut": false, "keeps_clips": true, "shows_lyrics": true, "chat_channel": "marea_norte",
        "saved_music": [
            { "uri": "spotify:playlist:1", "title": "Concentración", "subtitle": "Playlist" }, { "uri": "spotify:playlist:2", "title": "Cocina de domingo", "subtitle": "Playlist" },
            { "uri": "spotify:playlist:3", "title": "Manejar de noche", "subtitle": "Playlist" }, { "uri": "spotify:playlist:4", "title": "Gym", "subtitle": "Playlist" },
        ],
        "town": { "name": "Puerto Claro", "latitude": 0, "longitude": 0 },
    })
}

/// The week of the invented user, up to now.
pub fn journal() -> Value {
    const DAYS: [&[&str]; 7] = [&["todo", "focus", "agent"], &["meeting", "todo", "agent", "focus"], &["focus", "todo"], &["agent", "meeting", "todo", "agent"], &["todo", "focus", "meeting"], &["todo"], &[]];
    let now = ZonedDateTime::now();
    let monday = if now.weekday() == Weekday::Monday { now.date() } else { now.date().nth_weekday(-1, Weekday::Monday).unwrap_or(now.date()) };
    let pieces: Vec<_> = DAYS.iter().enumerate().flat_map(|(index, kinds)| {
        let at = monday.checked_add((index as i64).days()).ok().and_then(|day| day.at(0, 1, 0, 0).to_zoned_datetime(now.time_zone().clone()).ok()).filter(|at| *at <= now);
        kinds.iter().filter_map(move |kind| Some(json!({ "kind": kind, "at": at.as_ref()?.timestamp().to_string() })))
    }).collect();
    json!({ "pieces": pieces })
}

/// Texts copied before.
pub fn copied() -> [String; 3] {
    ["#FF5B2E".into(), "Nos vemos en la entrada principal a las 7:30".into(), "https://example.com/brief".into()]
}

/// Invented people who watch.
pub fn chat() -> Vec<ChatMessage> {
    let lines = [
        ("Vera", 0xFFA9D6, "esa portada quedó increíble".into()),
        ("kiwi_dev", 0x35D07F, "¿qué fuente es esa?".into()),
        ("Tomás", 0x4CB4FF, "¡primera vez que llego en vivo!".into()),
        ("lofi_lu", 0xFFC21A, "GG".into()),
    ];
    lines.map(|(name, color, text)| ChatMessage { id: name.into(), login: name.into(), author: name.into(), color, text }).into()
}

/// Two files on their way.
pub fn two_files() -> Vec<Download> {
    vec![
        Download { name: "Guía de marca.pdf".into(), fraction: Some(0.62), size: String::new() },
        Download { name: String::new(), fraction: Some(0.18), size: String::new() },
    ]
}
