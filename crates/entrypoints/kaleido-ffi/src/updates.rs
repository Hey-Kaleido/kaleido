//! New versions of the app exposed to the native apps, which install them.
use jiff::Timestamp;
use kaleido_application::{ReleaseSource, UpdateError, UpdateObserver};
use kaleido_domain::Release;
use kaleido_updates::GithubReleases;
use std::{path::Path, sync::Arc};

/// Why a new version was not found or downloaded.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum UpdateFailure {
    /// Too many questions; wait before asking again.
    #[error("busy")]
    Busy,
    /// The place where versions are published could not be reached.
    #[error("unreachable")]
    Unreachable,
    /// The file is not what was published.
    #[error("damaged")]
    Damaged,
    /// The file could not be saved.
    #[error("no room")]
    NoRoom,
    /// The user stopped the download.
    #[error("cancelled")]
    Cancelled,
}

impl From<UpdateError> for UpdateFailure {
    fn from(error: UpdateError) -> Self {
        match error {
            UpdateError::Busy => Self::Busy,
            UpdateError::Unreachable => Self::Unreachable,
            UpdateError::Damaged => Self::Damaged,
            UpdateError::NoRoom => Self::NoRoom,
            UpdateError::Cancelled => Self::Cancelled,
        }
    }
}

/// Follows the download of a version. Called from background threads.
#[uniffi::export(foreign)]
pub trait UpdateDownloadListener: Send + Sync {
    /// Receives how much is done, from 0 to 1, and says whether to go on.
    fn update_progress(&self, fraction: f64) -> bool;
}

struct Relay(Arc<dyn UpdateDownloadListener>);

impl UpdateObserver for Relay {
    fn update_progress(&self, fraction: f64) -> bool {
        self.0.update_progress(fraction)
    }
}

/// The published versions of the app.
#[derive(uniffi::Object)]
pub struct Releases(GithubReleases);

#[uniffi::export(async_runtime = "tokio")]
impl Releases {
    /// The public ones, or those of `server` to try an update before it is published.
    #[uniffi::constructor]
    pub fn new(server: Option<String>) -> Self {
        Self(server.map_or_else(GithubReleases::default, |server| GithubReleases::at(&server)))
    }

    /// The newest version, only when it is newer than `current` and has a file called `file`.
    pub async fn newer(&self, current: String, file: String) -> Result<Option<Release>, UpdateFailure> {
        Ok(self.0.newer(&current, &file).await?)
    }

    /// Saves the file of a version in `place`, only if it is exactly what was published.
    pub async fn download(&self, release: Release, place: String, listener: Arc<dyn UpdateDownloadListener>) -> Result<(), UpdateFailure> {
        Ok(self.0.download(&release, Path::new(&place), &Relay(listener)).await?)
    }
}

/// Whether a day has passed since Kaleido last looked for a new version.
#[uniffi::export]
pub fn is_look_due(last: Option<Timestamp>, now: Timestamp) -> bool {
    kaleido_domain::is_look_due(last, now)
}
