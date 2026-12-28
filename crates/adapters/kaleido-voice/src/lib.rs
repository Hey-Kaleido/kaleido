//! Natural voices that run on this computer: optional downloads, verified byte by byte, and the text they say.
mod helper;
mod language;
mod pack;
mod reactions;
mod supertonic;

use kaleido_application::{VoiceError, VoiceMaker, VoicePackObserver};
use kaleido_domain::without_reactions;
use pack::Engine;
pub use language::language_of;
pub use pack::{VoicePack, all_packs, packs};
use std::path::PathBuf;

/// One voice and its files. Nothing is loaded between one text and the next.
#[derive(Debug, Clone)]
pub struct NaturalVoice {
    pack: &'static VoicePack,
    folder: PathBuf,
    helper: Option<PathBuf>,
}

impl NaturalVoice {
    /// Keeps its files in a folder of its own inside `folder`. None when no voice has that id.
    pub fn new(id: &str, folder: impl Into<PathBuf>) -> Option<Self> {
        let pack = all_packs().iter().find(|pack| pack.id == id)?;
        Some(Self { pack, folder: folder.into().join(id), helper: None })
    }

    /// With the program that speaks for the large voices.
    pub fn with_helper(self, helper: Option<PathBuf>) -> Self {
        Self { helper, ..self }
    }

    /// Whether every file is in place.
    pub fn is_ready(&self) -> bool {
        (!self.pack.needs_helper() || self.helper.is_some()) && pack::is_ready(&self.pack.files, &self.folder)
    }

    /// Downloads what is missing. Nothing about the user is sent.
    pub async fn download(&self, observer: &dyn VoicePackObserver) -> Result<(), VoiceError> {
        pack::download(&self.pack.source, &self.pack.files, &self.folder, observer).await
    }

    /// Erases every file.
    pub fn remove(&self) -> Result<(), VoiceError> {
        if self.pack.needs_helper() {
            helper::stop();
        }
        pack::remove(&self.folder)
    }
}

impl VoiceMaker for NaturalVoice {
    fn say(&self, text: &str, language: &str, voice: &str, speed: f32) -> Result<Vec<f32>, VoiceError> {
        let known = self.pack.voices.iter().any(|name| name == voice) && self.pack.languages.iter().any(|code| code == language);
        if !known || !self.is_ready() {
            return Err(VoiceError::NotReady);
        }
        let reaction = if self.pack.engine == Engine::Qwen3 && self.pack.reacts {
            if text.contains("<laugh>") { " Laugh naturally and briefly while speaking." }
            else if text.contains("<sigh>") { " Let out a natural sigh while speaking." }
            else { "" }
        } else { "" };
        let text = if self.pack.reacts { reactions::performed(text, language, self.pack.engine) } else { without_reactions(text) };
        if self.pack.engine == Engine::Supertonic {
            return supertonic::say(&self.folder, &text, language, voice, speed);
        }
        let helper = self.helper.as_ref().ok_or(VoiceError::NotReady)?;
        let style = self.pack.voices.iter().position(|name| name == voice).and_then(|place| self.pack.styles.get(place));
        if text.is_empty() { return Ok(Vec::new()); }
        let style = format!("{}{reaction}", style.map_or("", String::as_str));
        helper::say(helper, &helper::Request {
            engine: self.pack.engine,
            folder: &self.folder,
            text: &text,
            language,
            voice,
            style: &style,
            sample: self.pack.samples.get(language).map_or("", String::as_str),
        })
    }
}
