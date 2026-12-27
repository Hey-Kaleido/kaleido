//! Questions for a language model, exposed to the native apps.
use crate::KaleidoCore;
use kaleido_application::{Brain, BrainError};
use kaleido_brain::Brains;
use kaleido_domain::{BrainSettings, Reply};

/// Why a question was not answered. Never carries the key.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum BrainFailure {
    /// No provider, model, key or safe address is set.
    #[error("not ready")]
    NotReady,
    /// The key was refused.
    #[error("bad key")]
    BadKey,
    /// Claude Code is not installed.
    #[error("no agent")]
    NoAgent,
    /// Claude Code has no session.
    #[error("signed out")]
    SignedOut,
    /// The account has no credit or reached its limit.
    #[error("limit reached")]
    LimitReached,
    /// The model or address does not exist.
    #[error("not found")]
    NotFound,
    /// The server could not be reached in time.
    #[error("unreachable")]
    Unreachable,
    /// The model declined to answer.
    #[error("declined")]
    Declined,
    /// Anything else, in the server's own words.
    #[error("{detail}")]
    Failed {
        /// What the server said.
        detail: String,
    },
}

impl From<BrainError> for BrainFailure {
    fn from(error: BrainError) -> Self {
        match error {
            BrainError::NotReady => Self::NotReady,
            BrainError::BadKey => Self::BadKey,
            BrainError::NoAgent => Self::NoAgent,
            BrainError::SignedOut => Self::SignedOut,
            BrainError::LimitReached => Self::LimitReached,
            BrainError::NotFound => Self::NotFound,
            BrainError::Unreachable => Self::Unreachable,
            BrainError::Declined => Self::Declined,
            BrainError::Failed(detail) => Self::Failed { detail },
        }
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl KaleidoCore {
    /// Sends a question to the chosen provider. The key is used for this call and not kept.
    /// `copied` is the text the user copied, only when the question is about it.
    /// `by_voice` tells whether the user said it instead of typing it.
    pub async fn ask(&self, question: String, copied: Option<String>, by_voice: bool, key: String) -> Result<Reply, BrainFailure> {
        let prompt = self.lock().ask(question.clone(), copied.as_deref(), by_voice);
        let answer = Brains.complete(&prompt, &key).await?;
        Ok(self.lock().answer(question, &answer, copied.is_some()))
    }

    /// Forgets the conversation.
    pub fn forget_conversation(&self) {
        self.lock().forget_conversation();
    }
}

/// Lists the models a key can use, which also proves that it works. Asks no question.
#[uniffi::export(async_runtime = "tokio")]
pub async fn brain_models(settings: BrainSettings, key: String) -> Result<Vec<String>, BrainFailure> {
    Ok(Brains.models(&settings, &key).await?)
}

/// The only host that may receive questions and the key; none when off or when the address is unsafe.
#[uniffi::export]
pub fn brain_host(settings: BrainSettings) -> Option<String> {
    settings.host()
}

/// Whether the server runs on this computer, so a key is optional.
#[uniffi::export]
pub fn brain_is_local(settings: BrainSettings) -> bool {
    settings.is_local()
}
