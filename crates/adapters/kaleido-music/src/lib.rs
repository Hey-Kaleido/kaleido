//! Reads the title and the picture of public Spotify pages with their oEmbed service. Needs no account and sends the address, nothing else.
use kaleido_application::{MusicLookup, MusicLookupError};
use kaleido_domain::{SavedMusic, spotify_page, spotify_uri};
use reqwest::{Client, StatusCode, redirect::Policy};
use serde::Deserialize;
use std::time::Duration;

const SERVER: &str = "https://open.spotify.com";
const PICTURES: [&str; 2] = [".scdn.co", ".spotifycdn.com"];
const PATIENCE: Duration = Duration::from_secs(15);

/// The public pages of Spotify.
#[derive(Debug, Clone)]
pub struct SpotifyPages {
    server: String,
}

impl Default for SpotifyPages {
    fn default() -> Self {
        Self { server: SERVER.into() }
    }
}

#[derive(Deserialize)]
struct Page {
    title: String,
    #[serde(default)]
    thumbnail_url: Option<String>,
}

impl MusicLookup for SpotifyPages {
    async fn find(&self, uri: &str) -> Result<SavedMusic, MusicLookupError> {
        let (uri, page) = spotify_uri(uri).zip(spotify_page(uri)).ok_or(MusicLookupError::Missing)?;
        let failed = |_: reqwest::Error| MusicLookupError::Unreachable;
        let client = Client::builder().redirect(Policy::none()).timeout(PATIENCE).build().map_err(failed)?;
        let response = client.get(format!("{}/oembed", self.server)).query(&[("url", page)]).send().await.map_err(failed)?;
        match response.status() {
            StatusCode::OK => {}
            StatusCode::BAD_REQUEST | StatusCode::NOT_FOUND => return Err(MusicLookupError::Missing),
            _ => return Err(MusicLookupError::Unreachable),
        }
        let Page { title, thumbnail_url } = response.json().await.map_err(failed)?;
        Ok(SavedMusic { uri, title, cover: thumbnail_url.filter(|address| is_picture(address)).unwrap_or_default() })
    }
}

impl SpotifyPages {
    /// Downloads a picture found by `find`. Any other address is ignored.
    pub async fn picture(&self, address: &str) -> Option<Vec<u8>> {
        if !is_picture(address) {
            return None;
        }
        let client = Client::builder().redirect(Policy::none()).timeout(PATIENCE).build().ok()?;
        let response = client.get(address).send().await.ok()?.error_for_status().ok()?;
        Some(response.bytes().await.ok()?.to_vec())
    }
}

/// Only Spotify's own picture servers are ever asked for a picture.
fn is_picture(address: &str) -> bool {
    let host = address.strip_prefix("https://").and_then(|rest| rest.split('/').next()).unwrap_or_default();
    PICTURES.iter().any(|end| host.ends_with(end)) && host.chars().all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '.' | '-'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::TcpListener, task::JoinHandle};

    const URI: &str = "spotify:playlist:37i9dQZF1DXcBWIGoYBM5M";

    /// Answers one request and returns its text.
    async fn serve(status: &'static str, body: &'static str) -> (SpotifyPages, JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        let request = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let (mut text, mut buffer) = (String::new(), [0; 1024]);
            while !text.contains("\r\n\r\n") {
                let count = stream.read(&mut buffer).await.unwrap();
                text.push_str(&String::from_utf8_lossy(&buffer[..count]));
            }
            let answer = format!("HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
            stream.write_all(answer.as_bytes()).await.unwrap();
            text
        });
        (SpotifyPages { server }, request)
    }

    #[tokio::test]
    async fn only_the_address_is_sent() {
        let (pages, request) = serve("200 OK", r#"{"title":"Gym","thumbnail_url":"https://i.scdn.co/image/ab"}"#).await;
        assert_eq!(pages.find(URI).await, Ok(SavedMusic { uri: URI.into(), title: "Gym".into(), cover: "https://i.scdn.co/image/ab".into() }));
        let request = request.await.unwrap();
        assert!(request.starts_with("GET /oembed?url=https%3A%2F%2Fopen.spotify.com%2Fplaylist%2F37i9dQZF1DXcBWIGoYBM5M HTTP/1.1"), "{request}");
        assert!(!request.to_lowercase().contains("user-agent"));
    }

    #[tokio::test]
    async fn pictures_from_other_places_are_ignored() {
        let (pages, _) = serve("200 OK", r#"{"title":"Gym","thumbnail_url":"https://scdn.co.example.com/a"}"#).await;
        assert_eq!(pages.find(URI).await.unwrap().cover, "");
    }

    #[tokio::test]
    async fn a_private_playlist_is_missing() {
        assert_eq!(serve("404 Not Found", "{}").await.0.find(URI).await, Err(MusicLookupError::Missing));
        assert_eq!(serve("500 Oops", "{}").await.0.find(URI).await, Err(MusicLookupError::Unreachable));
        assert_eq!(SpotifyPages::default().find("https://example.com").await, Err(MusicLookupError::Missing));
    }
}
