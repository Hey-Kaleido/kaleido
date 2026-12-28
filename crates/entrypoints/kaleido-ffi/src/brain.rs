//! Questions for a language model, exposed to the native apps.
use crate::KaleidoCore;
use crate::reasoning::{Lent, LocalModel};
use kaleido_application::{Brain, BrainError, consult};
use kaleido_brain::Brains;
use kaleido_domain::{BrainSettings, Prompt, Question, Reply, AnswerShape, Turn};
use std::sync::Arc;

#[uniffi::remote(Enum)]
pub enum AnswerShape {
    Words,
    Steps,
    List,
    Table,
}

#[uniffi::remote(Record)]
pub struct Question {
    pub text: String,
    pub copied: Option<String>,
    pub by_voice: bool,
    pub shape: AnswerShape,
}

#[uniffi::remote(Record)]
pub struct Turn {
    pub question: String,
    pub answer: String,
}

#[uniffi::remote(Record)]
pub struct Prompt {
    pub settings: BrainSettings,
    pub instructions: String,
    pub turns: Vec<Turn>,
    pub question: String,
}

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
    /// The question does not fit in what the model can read at once.
    #[error("too long")]
    TooLong,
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
            BrainError::TooLong => Self::TooLong,
            BrainError::Failed(detail) => Self::Failed { detail },
        }
    }
}

impl From<BrainFailure> for BrainError {
    fn from(failure: BrainFailure) -> Self {
        match failure {
            BrainFailure::NotReady => Self::NotReady,
            BrainFailure::BadKey => Self::BadKey,
            BrainFailure::NoAgent => Self::NoAgent,
            BrainFailure::SignedOut => Self::SignedOut,
            BrainFailure::LimitReached => Self::LimitReached,
            BrainFailure::NotFound => Self::NotFound,
            BrainFailure::Unreachable => Self::Unreachable,
            BrainFailure::Declined => Self::Declined,
            BrainFailure::TooLong => Self::TooLong,
            BrainFailure::Failed { detail } => Self::Failed(detail),
        }
    }
}

impl From<uniffi::UnexpectedUniFFICallbackError> for BrainFailure {
    fn from(error: uniffi::UnexpectedUniFFICallbackError) -> Self {
        Self::Failed { detail: error.reason }
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl KaleidoCore {
    /// Sends a question to the chosen provider. The key is used for this call and not kept.
    /// `model` is the one of this computer, used only when the user chose it.
    pub async fn ask(&self, question: Question, key: String, model: Arc<dyn LocalModel>) -> Result<Reply, BrainFailure> {
        let prompt = self.lock().ask(question.clone());
        let answer = consult(&Brains, &Lent(model), &prompt, &key).await?;
        Ok(self.lock().answer(question.text, &answer, question.copied.is_some()))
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

/// The only host that may receive questions and the key; none when off, when this computer answers or when the address is unsafe.
#[uniffi::export]
pub fn brain_host(settings: BrainSettings) -> Option<String> {
    settings.host()
}

/// Whether the server runs on this computer, so a key is optional.
#[uniffi::export]
pub fn brain_is_local(settings: BrainSettings) -> bool {
    settings.is_local()
}
