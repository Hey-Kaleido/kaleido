//! Looks up the words of a song in LRCLIB, a free and open database. Sends the title, the artist and the length, nothing else.
use kaleido_application::{LyricsError, LyricsSource};
use kaleido_domain::{Lyrics, SongQuery};
use reqwest::{Client, StatusCode, redirect::Policy};
use serde::Deserialize;
use std::time::Duration;

const SERVER: &str = "https://lrclib.net";
/// The service asks every app to say its name.
const AGENT: &str = concat!("Kaleido/", env!("CARGO_PKG_VERSION"), " (https://heykaleido.com)");
const PATIENCE: Duration = Duration::from_secs(15);

/// The LRCLIB service.
#[derive(Debug, Clone)]
pub struct Lrclib {
    server: String,
}

impl Default for Lrclib {
    fn default() -> Self {
        Self { server: SERVER.into() }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    #[serde(default)]
    instrumental: bool,
    synced_lyrics: Option<String>,
    plain_lyrics: Option<String>,
}

impl LyricsSource for Lrclib {
    async fn find(&self, song: &SongQuery) -> Result<Option<Lyrics>, LyricsError> {
        let failed = |_: reqwest::Error| LyricsError::Unreachable;
        let client = Client::builder().user_agent(AGENT).redirect(Policy::none()).timeout(PATIENCE).build().map_err(failed)?;
        let length = song.duration.round().to_string();
        let query = [("track_name", song.title.as_str()), ("artist_name", &song.artist), ("duration", &length)];
        let response = client.get(format!("{}/api/get", self.server)).query(&query).send().await.map_err(failed)?;
        match response.status() {
            StatusCode::OK => {}
            StatusCode::NOT_FOUND => return Ok(None),
            StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE => return Err(LyricsError::Busy),
            _ => return Err(LyricsError::Unreachable),
        }
        let record: Record = response.json().await.map_err(failed)?;
        if record.instrumental {
            return Ok(None);
        }
        let timed = record.synced_lyrics.as_deref().and_then(Lyrics::timed);
        Ok(timed.or_else(|| record.plain_lyrics.as_deref().and_then(Lyrics::plain)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::TcpListener, task::JoinHandle};

    /// Answers one request and returns its text.
    async fn serve(status: &'static str, body: &'static str) -> (Lrclib, JoinHandle<String>) {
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
        (Lrclib { server }, request)
    }

    fn song() -> SongQuery {
        SongQuery { title: "Paper & Boats".into(), artist: "Nobody".into(), duration: 180.4 }
    }

    #[tokio::test]
    async fn only_the_song_is_sent() {
        let (source, request) = serve("200 OK", r#"{"instrumental":false,"syncedLyrics":"[00:01.00] one","plainLyrics":"one"}"#).await;
        assert!(source.find(&song()).await.unwrap().unwrap().is_timed);
        let request = request.await.unwrap();
        assert!(request.starts_with("GET /api/get?track_name=Paper+%26+Boats&artist_name=Nobody&duration=180 HTTP/1.1"), "{request}");
        assert!(request.contains("Kaleido/"));
    }

    #[tokio::test]
    async fn plain_words_are_better_than_none() {
        let (source, _request) = serve("200 OK", r#"{"syncedLyrics":null,"plainLyrics":"one\ntwo"}"#).await;
        let lyrics = source.find(&song()).await.unwrap().unwrap();
        assert!(!lyrics.is_timed && lyrics.lines.len() == 2);
    }

    #[tokio::test]
    async fn absence_and_trouble_are_different() {
        for (status, body, expected) in [
            ("404 Not Found", "{}", Ok(None)), ("200 OK", r#"{"instrumental":true,"syncedLyrics":null,"plainLyrics":null}"#, Ok(None)),
            ("429 Too Many Requests", "{}", Err(LyricsError::Busy)), ("500 Internal Server Error", "", Err(LyricsError::Unreachable)),
            ("200 OK", "<html>", Err(LyricsError::Unreachable)), ("302 Found", "", Err(LyricsError::Unreachable)),
        ] {
            let (source, _request) = serve(status, body).await;
            assert_eq!(source.find(&song()).await, expected, "{status}");
        }
    }
}
