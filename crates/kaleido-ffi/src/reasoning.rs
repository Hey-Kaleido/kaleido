//! The model of the computer, lent by each native app, and what the core does with it.
use crate::KaleidoCore;
use crate::brain::BrainFailure;
use kaleido_application::BrainError;
use kaleido_domain::{Accepts, Command, Field, Prompt, Questionnaire, Step, Verdict};
use std::sync::Arc;

#[uniffi::remote(Enum)]
pub enum Accepts {
    Words,
    OneOf { options: Vec<String> },
    SomeOf { options: Vec<String>, most: u32 },
}

#[uniffi::remote(Record)]
pub struct Field {
    pub name: String,
    pub about: String,
    pub accepts: Accepts,
}

#[uniffi::remote(Record)]
pub struct Questionnaire {
    pub instructions: String,
    pub question: String,
    pub fields: Vec<Field>,
}

#[uniffi::remote(Record)]
pub struct Step {
    pub command: Command,
    pub words: String,
}

#[uniffi::remote(Enum)]
pub enum Verdict {
    Act { steps: Vec<Step> },
    Doubt { steps: Vec<Step> },
    Answer,
}

/// A language model that runs on this computer. It must send nothing anywhere.
#[uniffi::export(foreign)]
#[async_trait::async_trait]
pub trait LocalModel: Send + Sync {
    /// Fills in a form, one answer per field and in order. Several choices come separated by commas. None when it cannot.
    async fn fill(&self, form: Questionnaire) -> Option<Vec<String>>;
    /// Answers a question in its own words, following the instructions and the recent turns of the prompt.
    async fn write(&self, prompt: Prompt) -> Result<String, BrainFailure>;
}

pub(crate) struct Lent(pub(crate) Arc<dyn LocalModel>);

impl kaleido_application::LocalModel for Lent {
    async fn fill(&self, form: &Questionnaire) -> Option<Vec<String>> {
        self.0.fill(form.clone()).await
    }

    async fn write(&self, prompt: &Prompt) -> Result<String, BrainError> {
        Ok(self.0.write(prompt.clone()).await?)
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl KaleidoCore {
    /// Thinks a request over with the model of this computer. None when it could not.
    pub async fn reason(&self, request: String, model: Arc<dyn LocalModel>) -> Option<Verdict> {
        let now = self.lock().now();
        kaleido_application::think(&Lent(model), &request, &now).await
    }
}
