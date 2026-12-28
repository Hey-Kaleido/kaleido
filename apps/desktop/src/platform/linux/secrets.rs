//! The Secret Service: GNOME Keyring, KWallet or whatever the session offers.
use crate::ports::{Refusal, Secrets};
use secret_service::{EncryptionType, blocking::SecretService};
use std::collections::HashMap;

/// The keyring of the session.
pub struct Ring;

impl From<secret_service::Error> for Refusal {
    fn from(error: secret_service::Error) -> Self {
        match error {
            secret_service::Error::Unavailable => Self::Unsupported,
            _ => Self::Failed,
        }
    }
}

fn about(name: &str) -> HashMap<&str, &str> {
    HashMap::from([("application", "kaleido"), ("name", name)])
}

fn read(name: &str) -> Result<Option<Vec<u8>>, secret_service::Error> {
    let service = SecretService::connect(EncryptionType::Dh)?;
    let found = service.search_items(about(name))?;
    let Some(item) = found.unlocked.first().or(found.locked.first()) else { return Ok(None) };
    item.unlock()?;
    item.get_secret().map(Some)
}

impl Secrets for Ring {
    fn read(&self, name: &str) -> Option<String> {
        read(name).ok().flatten().and_then(|secret| String::from_utf8(secret).ok())
    }
    fn save(&self, name: &str, secret: &str) -> Result<(), Refusal> {
        let service = SecretService::connect(EncryptionType::Dh)?;
        let ring = service.get_default_collection()?;
        ring.unlock()?;
        ring.create_item(&format!("Kaleido: {name}"), about(name), secret.as_bytes(), true, "text/plain")?;
        Ok(())
    }
    fn erase(&self, name: &str) -> Result<(), Refusal> {
        let service = SecretService::connect(EncryptionType::Dh)?;
        let found = service.search_items(about(name))?;
        for item in found.unlocked.iter().chain(&found.locked) {
            item.unlock()?;
            item.delete()?;
        }
        Ok(())
    }
}
