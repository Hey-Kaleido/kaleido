//! Follows and controls the voice call of the Discord app open on this computer. Nothing else is read.
mod permit;
mod session;
mod socket;
mod wire;

use kaleido_application::{CallError, CallLink, CallObserver};
use kaleido_domain::CallAction;
use permit::{Grant, Proof, TOKEN_ADDRESS};
use session::{Order, Session};
use std::sync::Arc;
use tokio::{io::{AsyncRead, AsyncWrite}, sync::{mpsc, oneshot}};

/// An open connection. Dropping it closes the connection.
#[derive(Debug)]
pub struct DiscordLink {
    orders: mpsc::UnboundedSender<Order>,
}

impl DiscordLink {
    /// Connects as `app_id`. With a saved `permit` nobody is asked; without one, Discord asks the user.
    pub async fn connect(app_id: &str, permit: Option<String>, observer: Arc<dyn CallObserver>) -> Result<Self, CallError> {
        // The identifier travels to Discord, so only its own format is accepted.
        if app_id.is_empty() || !app_id.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(CallError::UnknownApp);
        }
        Self::start(socket::open().await?, app_id, permit, observer, TOKEN_ADDRESS).await
    }

    async fn start<S>(stream: S, app_id: &str, permit: Option<String>, observer: Arc<dyn CallObserver>, server: &str) -> Result<Self, CallError>
    where
        S: AsyncRead + AsyncWrite + Send + 'static,
    {
        let mut session = Session::open(stream, app_id).await?;
        let grant = match permit {
            Some(permit) => Grant::renew(server, app_id, &permit).await?,
            None => {
                let proof = Proof::new()?;
                let code = session.authorize(app_id, &proof).await?;
                Grant::exchange(server, app_id, &code, &proof).await?
            }
        };
        // The old permit no longer works, so the new one is saved before anything else can fail.
        observer.permit_changed(grant.permit);
        session.authenticate(&grant.token).await?;
        let (orders, inbox) = mpsc::unbounded_channel();
        tokio::spawn(async move {
            session.follow(inbox, observer.as_ref()).await;
            observer.call_link_closed();
        });
        Ok(Self { orders })
    }
}

impl CallLink for DiscordLink {
    async fn act(&self, action: CallAction) -> Result<(), CallError> {
        let (reply, answer) = oneshot::channel();
        self.orders.send(Order { action, reply }).map_err(|_| CallError::NotRunning)?;
        answer.await.map_err(|_| CallError::NotRunning)?
    }
}

#[cfg(test)]
mod tests;
