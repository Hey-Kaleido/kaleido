//! The natural voice exposed to the native apps.
use kaleido_application::{VoiceError, VoiceMaker, VoicePackObserver};
use kaleido_voice::Supertonic;
use std::sync::Arc;

/// Why the natural voice did not speak or was not installed.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum VoiceFailure {
    /// It is not installed, or does not know that voice or language.
    #[error("not ready")]
    NotReady,
    /// The files could not be downloaded.
    #[error("unreachable")]
    Unreachable,
    /// A file is not what it should be.
    #[error("damaged")]
    Damaged,
    /// The files could not be saved or erased.
    #[error("no room")]
    NoRoom,
    /// The user stopped the download.
    #[error("cancelled")]
    Cancelled,
}

impl From<VoiceError> for VoiceFailure {
    fn from(error: VoiceError) -> Self {
        match error {
            VoiceError::NotReady => Self::NotReady,
            VoiceError::Unreachable => Self::Unreachable,
            VoiceError::Damaged => Self::Damaged,
            VoiceError::NoRoom => Self::NoRoom,
            VoiceError::Cancelled => Self::Cancelled,
        }
    }
}

/// Follows a download. Called from background threads.
#[uniffi::export(foreign)]
pub trait VoiceDownloadListener: Send + Sync {
    /// Receives how much is done, from 0 to 1, and says whether to go on.
    fn voice_progress(&self, fraction: f64) -> bool;
}

struct Relay(Arc<dyn VoiceDownloadListener>);

impl VoicePackObserver for Relay {
    fn voice_progress(&self, fraction: f64) -> bool {
        self.0.voice_progress(fraction)
    }
}

/// The natural voice and its files.
#[derive(uniffi::Object)]
pub struct NaturalVoice {
    voice: Supertonic,
}

#[uniffi::export(async_runtime = "tokio")]
impl NaturalVoice {
    /// Keeps its files in `folder`, which belongs to it alone.
    #[uniffi::constructor]
    pub fn new(folder: String) -> Self {
        Self { voice: Supertonic::new(folder) }
    }

    /// Whether it can speak.
    pub fn is_ready(&self) -> bool {
        self.voice.is_ready()
    }

    /// Downloads what is missing.
    pub async fn download(&self, listener: Arc<dyn VoiceDownloadListener>) -> Result<(), VoiceFailure> {
        Ok(self.voice.download(&Relay(listener)).await?)
    }

    /// Erases its files.
    pub fn remove(&self) -> Result<(), VoiceFailure> {
        Ok(self.voice.remove()?)
    }

    /// Says a text. Returns mono samples as 32-bit floats, little endian.
    pub async fn say(&self, text: String, language: String, voice: String, speed: f32) -> Result<Vec<u8>, VoiceFailure> {
        let maker = self.voice.clone();
        let work = tokio::task::spawn_blocking(move || maker.say(&text, &language, &voice, speed));
        let samples = work.await.map_err(|_| VoiceFailure::Damaged)??;
        Ok(samples.into_iter().flat_map(f32::to_le_bytes).collect())
    }
}

/// Names of its voices.
#[uniffi::export]
pub fn natural_voices() -> Vec<String> {
    kaleido_voice::VOICES.map(String::from).into()
}

/// Languages it speaks, as two letters.
#[uniffi::export]
pub fn natural_languages() -> Vec<String> {
    kaleido_voice::LANGUAGES.map(String::from).into()
}

/// Samples per second of everything it says.
#[uniffi::export]
pub fn natural_sample_rate() -> u32 {
    kaleido_voice::SAMPLE_RATE
}

/// Size of its download in bytes.
#[uniffi::export]
pub fn natural_voice_size() -> u64 {
    kaleido_voice::DOWNLOAD_SIZE
}
