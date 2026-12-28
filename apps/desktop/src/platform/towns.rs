//! Towns by name.
use crate::ports::{Refusal, TownFinder};
use kaleido_domain::Town;
use kaleido_weather::OpenStreetMap;
use std::{future::Future, pin::Pin};

/// The maps of OpenStreetMap.
pub struct Maps;

impl TownFinder for Maps {
    fn find(&self, name: String) -> Pin<Box<dyn Future<Output = Result<Vec<Town>, Refusal>> + Send>> {
        Box::pin(async move { OpenStreetMap::default().find(&name).await.map_err(|_| Refusal::Failed) })
    }
}
