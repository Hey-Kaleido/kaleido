//! Sends a question to whoever the user chose to answer it.
use crate::{Brain, BrainError, LocalModel};
use kaleido_domain::{BrainProvider, Prompt};

/// Asks the model of this computer or the outside provider, never one in place of the other.
pub async fn consult(outside: &impl Brain, local: &impl LocalModel, prompt: &Prompt, key: &str) -> Result<String, BrainError> {
    let answer = match prompt.settings.provider {
        BrainProvider::OnDevice => local.write(prompt).await?,
        _ => outside.complete(prompt, key).await?,
    };
    if answer.trim().is_empty() { Err(BrainError::Declined) } else { Ok(answer) }
}
