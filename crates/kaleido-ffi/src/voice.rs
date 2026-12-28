//! The natural voice exposed to the native apps.
use kaleido_application::{VoiceError, VoiceMaker, VoicePackObserver};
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

/// A voice that can be downloaded.
#[derive(uniffi::Record)]
pub struct NaturalVoicePack {
    /// Unique.
    pub id: String,
    /// Name shown to the user.
    pub name: String,
    /// Who made it.
    pub author: String,
    /// Name of its license.
    pub license: String,
    /// Where the license can be read.
    pub license_url: String,
    /// Languages it speaks, as two letters.
    pub languages: Vec<String>,
    /// Names of its speakers. The first one is the default.
    pub voices: Vec<String>,
    /// What people see for each speaker, in the same order.
    pub names: Vec<String>,
    /// Whether only who already has it sees it.
    pub is_retired: bool,
    /// Size of its download in bytes.
    pub size: u64,
    /// Samples per second of what it says.
    pub sample_rate: u32,
    /// Whether it needs the helper of the app, which runs large voices on Macs with Apple silicon. It ignores the speed.
    pub needs_helper: bool,
}

/// Every voice that can be downloaded. The large ones are only offered with their helper.
#[uniffi::export]
pub fn natural_voice_packs(has_helper: bool) -> Vec<NaturalVoicePack> {
    let record = |pack: &kaleido_voice::VoicePack| NaturalVoicePack {
        size: pack.size(),
        sample_rate: pack.sample_rate,
        needs_helper: pack.needs_helper(),
        is_retired: pack.is_retired,
        id: pack.id.clone(),
        name: pack.name.clone(),
        author: pack.author.clone(),
        license: pack.license.clone(),
        license_url: pack.license_url.clone(),
        languages: pack.languages.clone(),
        voices: pack.voices.clone(),
        names: pack.voices.iter().map(|voice| pack.name_of(voice).to_owned()).collect(),
    };
    kaleido_voice::all_packs().iter().filter(|pack| has_helper || !pack.needs_helper()).map(record).collect()
}

/// One natural voice and its files.
#[derive(uniffi::Object)]
pub struct NaturalVoice {
    voice: Option<kaleido_voice::NaturalVoice>,
}

impl NaturalVoice {
    fn known(&self) -> Result<&kaleido_voice::NaturalVoice, VoiceFailure> {
        self.voice.as_ref().ok_or(VoiceFailure::NotReady)
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl NaturalVoice {
    /// Keeps its files in a folder of its own inside `folder`. With an unknown id it is never ready. `helper` is the program that runs the large ones.
    #[uniffi::constructor]
    pub fn new(id: String, folder: String, helper: Option<String>) -> Self {
        Self { voice: kaleido_voice::NaturalVoice::new(&id, folder).map(|voice| voice.with_helper(helper.map(Into::into))) }
    }

    /// Whether it can speak.
    pub fn is_ready(&self) -> bool {
        self.voice.as_ref().is_some_and(kaleido_voice::NaturalVoice::is_ready)
    }

    /// Downloads what is missing.
    pub async fn download(&self, listener: Arc<dyn VoiceDownloadListener>) -> Result<(), VoiceFailure> {
        Ok(self.known()?.download(&Relay(listener)).await?)
    }

    /// Erases its files.
    pub fn remove(&self) -> Result<(), VoiceFailure> {
        Ok(self.known()?.remove()?)
    }

    /// Says a text. Returns mono samples as 32-bit floats, little endian.
    pub async fn say(&self, text: String, language: String, voice: String, speed: f32) -> Result<Vec<u8>, VoiceFailure> {
        let maker = self.known()?.clone();
        let work = tokio::task::spawn_blocking(move || maker.say(&text, &language, &voice, speed));
        let samples = work.await.map_err(|_| VoiceFailure::Damaged)??;
        Ok(samples.into_iter().flat_map(f32::to_le_bytes).collect())
    }
}

/// The same text for a voice that cannot laugh or sigh.
#[uniffi::export]
pub fn text_without_reactions(text: String) -> String {
    kaleido_domain::without_reactions(&text)
}
