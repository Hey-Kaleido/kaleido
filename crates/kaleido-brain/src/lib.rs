//! Language model adapters. Each one talks to a single host with the user's own key, or to the user's own Claude Code.
mod claude;
mod claude_code;
mod compatible;

use kaleido_application::{Brain, BrainError};
use kaleido_domain::{BrainProvider, BrainSettings, Prompt};
use std::time::Duration;

const PATIENCE: Duration = Duration::from_secs(90);

/// Sends each prompt to the provider named in its settings.
#[derive(Debug, Clone, Copy, Default)]
pub struct Brains;

impl Brain for Brains {
    async fn complete(&self, prompt: &Prompt, key: &str) -> Result<String, BrainError> {
        check(&prompt.settings, key)?;
        if prompt.settings.model().is_empty() {
            return Err(BrainError::NotReady);
        }
        let answer = match prompt.settings.provider {
            BrainProvider::Claude => claude::complete(prompt, key).await?,
            BrainProvider::ClaudeCode => claude_code::complete(prompt, &claude_code::shell()).await?,
            _ => compatible::complete(prompt, key).await?,
        };
        if answer.trim().is_empty() { Err(BrainError::Declined) } else { Ok(answer) }
    }

    async fn models(&self, settings: &BrainSettings, key: &str) -> Result<Vec<String>, BrainError> {
        check(settings, key)?;
        match settings.provider {
            BrainProvider::Claude => claude::models(key).await,
            BrainProvider::ClaudeCode => claude_code::check(&claude_code::shell()).await.map(|()| Vec::new()),
            _ => compatible::models(settings, key).await,
        }
    }
}

fn check(settings: &BrainSettings, key: &str) -> Result<(), BrainError> {
    if settings.provider == BrainProvider::ClaudeCode {
        return Ok(());
    }
    let is_ready = settings.host().is_some() && (!key.is_empty() || settings.is_local());
    if is_ready { Ok(()) } else { Err(BrainError::NotReady) }
}
