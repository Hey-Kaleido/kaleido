//! A natural voice that runs on this computer: an optional download, verified byte by byte, and the text it says.
mod model;
mod pack;

use kaleido_application::{VoiceError, VoiceMaker, VoicePackObserver};
use std::path::PathBuf;

/// Samples per second of everything it says.
pub const SAMPLE_RATE: u32 = 44_100;
/// Size of the download in bytes.
pub const DOWNLOAD_SIZE: u64 = pack::total();
/// Voices it comes with.
pub const VOICES: [&str; 10] = ["F1", "F2", "F3", "F4", "F5", "M1", "M2", "M3", "M4", "M5"];
/// Languages it speaks.
pub const LANGUAGES: [&str; 5] = ["en", "es", "fr", "ko", "pt"];

/// Supertonic 2, by Supertone. Nothing is loaded between one text and the next.
#[derive(Debug, Clone)]
pub struct Supertonic {
    folder: PathBuf,
}

impl Supertonic {
    /// Keeps its files in `folder`, which belongs to it alone.
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        Self { folder: folder.into() }
    }

    /// Whether every file is in place.
    pub fn is_ready(&self) -> bool {
        pack::is_ready(&self.folder)
    }

    /// Downloads what is missing. Nothing about the user is sent.
    pub async fn download(&self, observer: &dyn VoicePackObserver) -> Result<(), VoiceError> {
        pack::download(pack::SOURCE, pack::FILES, &self.folder, observer).await
    }

    /// Erases every file.
    pub fn remove(&self) -> Result<(), VoiceError> {
        pack::remove(&self.folder)
    }
}

impl VoiceMaker for Supertonic {
    fn say(&self, text: &str, language: &str, voice: &str, speed: f32) -> Result<Vec<f32>, VoiceError> {
        let known = VOICES.contains(&voice) && LANGUAGES.contains(&language);
        if !known || !self.is_ready() {
            return Err(VoiceError::NotReady);
        }
        model::say(&self.folder, text, language, voice, speed)
    }
}
