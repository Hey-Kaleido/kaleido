//! Sign-in without a shared secret (OAuth with PKCE). Talks to discord.com only.
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use kaleido_application::CallError;
use reqwest::{Client, StatusCode, redirect::Policy};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::time::Duration;

pub(crate) const TOKEN_ADDRESS: &str = "https://discord.com/api/oauth2/token";
/// Registered in the user's Discord application. Nothing listens there: the code arrives through the local connection.
pub(crate) const REDIRECT: &str = "http://127.0.0.1";
const PATIENCE: Duration = Duration::from_secs(20);

/// Proves that whoever asked for the code is who spends it.
pub(crate) struct Proof {
    verifier: String,
}

impl Proof {
    pub(crate) fn new() -> Result<Self, CallError> {
        let mut bytes = [0; 48];
        getrandom::fill(&mut bytes).map_err(|error| CallError::Failed(error.to_string()))?;
        Ok(Self { verifier: URL_SAFE_NO_PAD.encode(bytes) })
    }

    pub(crate) fn challenge(&self) -> String {
        URL_SAFE_NO_PAD.encode(Sha256::digest(&self.verifier))
    }
}

/// Access for this connection, and the permit that gets the next one.
pub(crate) struct Grant {
    pub(crate) token: String,
    pub(crate) permit: String,
}

impl Grant {
    pub(crate) async fn exchange(server: &str, app_id: &str, code: &str, proof: &Proof) -> Result<Self, CallError> {
        let form = [
            ("grant_type", "authorization_code"), ("client_id", app_id), ("code", code), ("redirect_uri", REDIRECT), ("code_verifier", &proof.verifier),
        ];
        Self::request(server, &form).await
    }

    pub(crate) async fn renew(server: &str, app_id: &str, permit: &str) -> Result<Self, CallError> {
        Self::request(server, &[("grant_type", "refresh_token"), ("client_id", app_id), ("refresh_token", permit)]).await
    }

    async fn request(server: &str, form: &[(&str, &str)]) -> Result<Self, CallError> {
        // The address could show up in an error, never the secrets: they travel in the body.
        let failed = |error: reqwest::Error| if error.is_decode() { CallError::Failed("unexpected answer".into()) } else { CallError::Unreachable };
        let client = Client::builder().redirect(Policy::none()).timeout(PATIENCE).build().map_err(failed)?;
        let response = client.post(server).form(form).send().await.map_err(failed)?;
        match response.status() {
            status if status.is_success() => {}
            StatusCode::BAD_REQUEST | StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => return Err(CallError::NotAllowed),
            StatusCode::NOT_FOUND => return Err(CallError::UnknownApp),
            status if status.is_server_error() => return Err(CallError::Unreachable),
            status => return Err(CallError::Failed(status.to_string())),
        }
        let body: Value = response.json().await.map_err(failed)?;
        let text = |name: &str| body[name].as_str().map(String::from).ok_or_else(|| CallError::Failed("unexpected answer".into()));
        Ok(Self { token: text("access_token")?, permit: text("refresh_token")? })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Values from RFC 7636, appendix B.
    #[test]
    fn the_challenge_follows_the_standard() {
        let proof = Proof { verifier: "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk".into() };
        assert_eq!(proof.challenge(), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }

    #[test]
    fn every_proof_is_new_and_long_enough() {
        let (one, two) = (Proof::new().unwrap(), Proof::new().unwrap());
        assert!(one.verifier != two.verifier && (43..=128).contains(&one.verifier.len()));
    }
}
