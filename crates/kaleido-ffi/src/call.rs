//! Voice calls exposed to the native apps.
use kaleido_application::{CallError, CallLink, CallObserver};
use kaleido_discord::DiscordLink;
use kaleido_domain::{Call, CallAction};
use std::sync::Arc;

/// Why Discord could not be reached or did not obey.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum CallFailure {
    /// Discord is not open.
    #[error("not running")]
    NotRunning,
    /// The user has not allowed the connection, or withdrew it.
    #[error("not allowed")]
    NotAllowed,
    /// Discord does not know this application.
    #[error("unknown application")]
    UnknownApp,
    /// Discord did not answer in time.
    #[error("unreachable")]
    Unreachable,
    /// Nobody asked and it solves itself, so the user is not told. Try again later.
    #[error("not now")]
    NotNow,
    /// Anything else, in Discord's own words.
    #[error("{detail}")]
    Failed {
        /// What Discord said.
        detail: String,
    },
}

impl From<CallError> for CallFailure {
    fn from(error: CallError) -> Self {
        match error {
            CallError::NotRunning => Self::NotRunning,
            CallError::NotAllowed => Self::NotAllowed,
            CallError::UnknownApp => Self::UnknownApp,
            CallError::Unreachable => Self::Unreachable,
            CallError::Failed(detail) => Self::Failed { detail },
        }
    }
}

/// Learns what happens in the user's calls. Called from background threads.
#[uniffi::export(foreign)]
pub trait CallListener: Send + Sync {
    /// The user joined, left or changed something; none outside a call.
    fn call_changed(&self, call: Option<Call>);
    /// The permission to reconnect was renewed; keep it as a secret and forget the previous one.
    fn permit_changed(&self, permit: String);
    /// The connection ended.
    fn call_link_closed(&self);
}

struct Relay(Arc<dyn CallListener>);

impl CallObserver for Relay {
    fn call_changed(&self, call: Option<Call>) {
        self.0.call_changed(call);
    }
    fn permit_changed(&self, permit: String) {
        self.0.permit_changed(permit);
    }
    fn call_link_closed(&self) {
        self.0.call_link_closed();
    }
}

/// An open connection with the Discord app on this computer.
#[derive(uniffi::Object)]
pub struct DiscordCall(DiscordLink);

#[uniffi::export(async_runtime = "tokio")]
impl DiscordCall {
    /// Does something in the current call.
    pub async fn act(&self, action: CallAction) -> Result<(), CallFailure> {
        Ok(self.0.act(action).await?)
    }
}

/// The identifier of a Discord application in what the user typed: it has only digits.
#[uniffi::export]
pub fn call_app_id(text: &str) -> String {
    kaleido_domain::call_app_id(text)
}

/// Connects as `app_id`. With a saved `permit` nobody is asked; without one, Discord asks the user.
/// Fails with `NotNow` only when there is a permit.
#[uniffi::export(async_runtime = "tokio")]
pub async fn connect_discord(app_id: String, permit: Option<String>, listener: Arc<dyn CallListener>) -> Result<Arc<DiscordCall>, CallFailure> {
    let is_asking = permit.is_none();
    match DiscordLink::connect(&app_id, permit, Arc::new(Relay(listener))).await {
        Ok(link) => Ok(Arc::new(DiscordCall(link))),
        Err(error) if !is_asking && error.is_passing() => Err(CallFailure::NotNow),
        Err(error) => Err(error.into()),
    }
}
