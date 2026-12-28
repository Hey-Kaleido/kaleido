//! The studio app exposed to the native apps.
use kaleido_application::{StudioError, StudioLink, StudioObserver};
use kaleido_domain::{Recorder, Studio, StudioAction};
use kaleido_studio::ObsLink;
use std::sync::Arc;

/// Why the studio app could not be reached or did not obey.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum StudioFailure {
    /// It is not open, or does not accept connections.
    #[error("not running")]
    NotRunning,
    /// The password is missing or wrong.
    #[error("wrong password")]
    WrongPassword,
    /// It did not answer in time.
    #[error("unreachable")]
    Unreachable,
    /// Anything else, in its own words.
    #[error("{detail}")]
    Failed {
        /// What it said.
        detail: String,
    },
}

impl From<StudioError> for StudioFailure {
    fn from(error: StudioError) -> Self {
        match error {
            StudioError::NotRunning => Self::NotRunning,
            StudioError::WrongPassword => Self::WrongPassword,
            StudioError::Unreachable => Self::Unreachable,
            StudioError::Failed(detail) => Self::Failed { detail },
        }
    }
}

/// Learns what the studio app is doing. Called from background threads.
#[uniffi::export(foreign)]
pub trait StudioListener: Send + Sync {
    /// A recording or a stream started or ended.
    fn studio_changed(&self, studio: Studio);
    /// The connection ended.
    fn studio_link_closed(&self);
}

struct Relay(Arc<dyn StudioListener>);

impl StudioObserver for Relay {
    fn studio_changed(&self, studio: Studio) {
        self.0.studio_changed(studio);
    }
    fn studio_link_closed(&self) {
        self.0.studio_link_closed();
    }
}

/// An open connection with OBS on this computer.
#[derive(uniffi::Object)]
pub struct ObsStudio(ObsLink);

#[uniffi::export(async_runtime = "tokio")]
impl ObsStudio {
    /// Starts or ends a recording or a stream.
    pub async fn act(&self, action: StudioAction) -> Result<(), StudioFailure> {
        Ok(self.0.act(action).await?)
    }
}

/// Connects to OBS on this computer. The password is never sent, only a proof of it.
#[uniffi::export(async_runtime = "tokio")]
pub async fn connect_obs(port: u16, password: Option<String>, listener: Arc<dyn StudioListener>) -> Result<Arc<ObsStudio>, StudioFailure> {
    Ok(Arc::new(ObsStudio(ObsLink::connect(port, password.as_deref(), Arc::new(Relay(listener))).await?)))
}

#[uniffi::remote(Enum)]
pub enum Recorder {
    Kaleido,
    Studio,
}

/// Whose recording "stop recording" is about. None when nobody records.
#[uniffi::export]
pub fn recorder_to_stop(kaleido_records: bool, studio_records: bool) -> Option<Recorder> {
    kaleido_domain::recorder_to_stop(kaleido_records, studio_records)
}
