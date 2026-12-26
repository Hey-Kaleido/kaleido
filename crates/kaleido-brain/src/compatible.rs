use crate::PATIENCE;
use kaleido_application::BrainError;
use kaleido_domain::{BrainSettings, Prompt};
use reqwest::{Client, RequestBuilder, StatusCode, redirect::Policy};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

const LONGEST_ERROR: usize = 200;

#[derive(Serialize)]
struct Message<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Serialize)]
struct Request<'a> {
    model: &'a str,
    messages: Vec<Message<'a>>,
}

#[derive(Deserialize)]
struct Completion {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Text,
}

#[derive(Deserialize)]
struct Text {
    content: Option<String>,
}

#[derive(Deserialize)]
struct Models {
    data: Vec<Model>,
}

#[derive(Deserialize)]
struct Model {
    id: String,
}

#[derive(Deserialize)]
struct Problem {
    error: Detail,
}

#[derive(Deserialize)]
struct Detail {
    message: String,
}

/// Asks a server that speaks the OpenAI chat format.
pub async fn complete(prompt: &Prompt, key: &str) -> Result<String, BrainError> {
    let mut messages = vec![Message { role: "system", content: &prompt.instructions }];
    for turn in &prompt.turns {
        messages.push(Message { role: "user", content: &turn.question });
        messages.push(Message { role: "assistant", content: &turn.answer });
    }
    messages.push(Message { role: "user", content: &prompt.question });
    let body = Request { model: prompt.settings.model(), messages };
    let request = client()?.post(url(&prompt.settings, "chat/completions")).json(&body);
    let reply: Completion = send(request, key).await?;
    Ok(reply.choices.into_iter().next().and_then(|choice| choice.message.content).unwrap_or_default())
}

/// Models the server offers.
pub async fn models(settings: &BrainSettings, key: &str) -> Result<Vec<String>, BrainError> {
    let reply: Models = send(client()?.get(url(settings, "models")), key).await?;
    Ok(reply.data.into_iter().map(|model| model.id).collect())
}

fn url(settings: &BrainSettings, path: &str) -> String {
    format!("{}/{path}", settings.address.trim().trim_end_matches('/'))
}

fn client() -> Result<Client, BrainError> {
    // A redirect could carry the question to a host the user never chose.
    Client::builder().timeout(PATIENCE).redirect(Policy::none()).build().map_err(|error| BrainError::Failed(error.to_string()))
}

async fn send<T: DeserializeOwned>(request: RequestBuilder, key: &str) -> Result<T, BrainError> {
    let request = if key.is_empty() { request } else { request.bearer_auth(key) };
    let reply = request.send().await.map_err(|error| if error.is_builder() { BrainError::BadKey } else { BrainError::Unreachable })?;
    match reply.status() {
        status if status.is_success() => reply.json().await.map_err(|_| BrainError::Failed("Unexpected answer from the server.".into())),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(BrainError::BadKey),
        StatusCode::TOO_MANY_REQUESTS | StatusCode::PAYMENT_REQUIRED => Err(BrainError::LimitReached),
        StatusCode::NOT_FOUND => Err(BrainError::NotFound),
        status => {
            let detail = reply.json::<Problem>().await.map_or_else(|_| status.to_string(), |problem| problem.error.message);
            Err(BrainError::Failed(detail.chars().take(LONGEST_ERROR).collect()))
        }
    }
}
