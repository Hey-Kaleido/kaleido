//! Natural voices that run on this computer: optional downloads, verified byte by byte, and the text they say.
mod language;
mod pack;
mod supertonic;

use kaleido_application::{VoiceError, VoiceMaker, VoicePackObserver};
use kaleido_domain::without_reactions;
use pack::Engine;
pub use language::language_of;
pub use pack::{VoicePack, packs};
use std::path::PathBuf;

/// Samples per second of everything a voice says.
pub const SAMPLE_RATE: u32 = 44_100;

/// One voice and its files. Nothing is loaded between one text and the next.
#[derive(Debug, Clone)]
pub struct NaturalVoice {
    pack: &'static VoicePack,
    folder: PathBuf,
}

impl NaturalVoice {
    /// Keeps its files in a folder of its own inside `folder`. None when no voice has that id.
    pub fn new(id: &str, folder: impl Into<PathBuf>) -> Option<Self> {
        let pack = packs().iter().find(|pack| pack.id == id)?;
        Some(Self { pack, folder: folder.into().join(id) })
    }

    /// Whether every file is in place.
    pub fn is_ready(&self) -> bool {
        pack::is_ready(&self.pack.files, &self.folder)
    }

    /// Downloads what is missing. Nothing about the user is sent.
    pub async fn download(&self, observer: &dyn VoicePackObserver) -> Result<(), VoiceError> {
        pack::download(&self.pack.source, &self.pack.files, &self.folder, observer).await
    }

    /// Erases every file.
    pub fn remove(&self) -> Result<(), VoiceError> {
        pack::remove(&self.folder)
    }
}

impl VoiceMaker for NaturalVoice {
    fn say(&self, text: &str, language: &str, voice: &str, speed: f32) -> Result<Vec<f32>, VoiceError> {
        let known = self.pack.voices.iter().any(|name| name == voice) && self.pack.languages.iter().any(|code| code == language);
        if !known || !self.is_ready() {
            return Err(VoiceError::NotReady);
        }
        match self.pack.engine {
            Engine::Supertonic => supertonic::say(&self.folder, &if self.pack.reacts { text.to_owned() } else { without_reactions(text) }, language, voice, speed),
        }
    }
}
