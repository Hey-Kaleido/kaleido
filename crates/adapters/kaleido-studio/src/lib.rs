//! Follows and controls the OBS Studio open on this computer, through the WebSocket server it includes.
mod session;

use kaleido_application::{StudioError, StudioLink, StudioObserver};
use kaleido_domain::StudioAction;
use session::{Order, Session};
use std::{net::Ipv4Addr, sync::Arc};
use tokio::sync::{mpsc, oneshot};

/// An open connection. Dropping it closes the connection.
#[derive(Debug)]
pub struct ObsLink {
    orders: mpsc::UnboundedSender<Order>,
}

impl ObsLink {
    /// Connects to `port` on this computer only. The password is never sent, only a proof of it.
    pub async fn connect(port: u16, password: Option<&str>, observer: Arc<dyn StudioObserver>) -> Result<Self, StudioError> {
        let mut session = Session::open((Ipv4Addr::LOCALHOST, port), password).await?;
        observer.studio_changed(session.studio);
        let (orders, inbox) = mpsc::unbounded_channel();
        tokio::spawn(async move {
            session.follow(inbox, observer.as_ref()).await;
            observer.studio_link_closed();
        });
        Ok(Self { orders })
    }
}

impl StudioLink for ObsLink {
    async fn act(&self, action: StudioAction) -> Result<(), StudioError> {
        let (reply, answer) = oneshot::channel();
        self.orders.send(Order { action, reply }).map_err(|_| StudioError::NotRunning)?;
        answer.await.map_err(|_| StudioError::NotRunning)?
    }
}

#[cfg(test)]
mod tests;
