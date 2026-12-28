use crate::PATIENCE;
use anthropic::{ApiErrorKind, CallError, Client};
use anthropic::types::beta::messages::{BetaContentBlock, BetaEffortLevel, BetaFallbacksParam, BetaMessageParam, BetaOutputConfig, BetaStopReason, MessageCreateParams};
use anthropic::types::models::ModelListParams;
use kaleido_application::BrainError;
use kaleido_domain::Prompt;

// Fixed, so no environment variable can send the key elsewhere.
const ADDRESS: &str = "https://api.anthropic.com";
const MAX_TOKENS: i64 = 16_000;
const FALLBACK_BETA: &str = "server-side-fallback-2026-07-01";

/// Asks Claude.
pub async fn complete(prompt: &Prompt, key: &str) -> Result<String, BrainError> {
    let model = prompt.settings.model();
    let mut messages = Vec::new();
    for turn in &prompt.turns {
        messages.push(BetaMessageParam::user(turn.question.as_str()));
        messages.push(BetaMessageParam::assistant(turn.answer.as_str()));
    }
    messages.push(BetaMessageParam::user(prompt.question.as_str()));
    let mut params = MessageCreateParams::new(model, messages, MAX_TOKENS)
        .system(prompt.instructions.as_str())
        .output_config(BetaOutputConfig::new().effort(BetaEffortLevel::Low));
    // Haiku has no server-side fallback.
    if !model.contains("haiku") {
        params = params.add_beta(FALLBACK_BETA).fallbacks(BetaFallbacksParam::Default);
    }
    let message = client(key)?.beta().messages().create(params).await.map_err(read_error)?;
    if message.stop_reason == Some(BetaStopReason::Refusal) {
        return Err(BrainError::Declined);
    }
    let mut answer = String::new();
    for block in &message.content {
        match block {
            BetaContentBlock::Text(block) => answer.push_str(&block.text),
            // What came before belongs to the model that declined.
            block if block.kind() == "fallback" => answer.clear(),
            _ => {}
        }
    }
    Ok(answer)
}

/// Models the key can use.
pub async fn models(key: &str) -> Result<Vec<String>, BrainError> {
    let page = client(key)?.models().list(ModelListParams::new()).await.map_err(read_error)?;
    Ok(page.data.into_iter().map(|model| model.id).collect())
}

fn client(key: &str) -> Result<Client, BrainError> {
    let builder = Client::builder().base_url(ADDRESS).api_key(key).timeout(PATIENCE).max_retries(1);
    // A malformed key is the only thing that can fail here.
    builder.build().map_err(|_| BrainError::BadKey)
}

fn read_error(error: CallError) -> BrainError {
    match error {
        CallError::Api(error) => match error.kind() {
            ApiErrorKind::Authentication | ApiErrorKind::PermissionDenied => BrainError::BadKey,
            ApiErrorKind::RateLimit | ApiErrorKind::PaymentRequired => BrainError::LimitReached,
            ApiErrorKind::NotFound => BrainError::NotFound,
            _ if error.to_string().contains("credit balance") => BrainError::LimitReached,
            _ => BrainError::Failed(error.to_string()),
        },
        CallError::Timeout(_) | CallError::Connection(_) => BrainError::Unreachable,
        error => BrainError::Failed(error.to_string()),
    }
}
