//! Finds new versions of Kaleido in its public releases on GitHub and downloads them. Sends nothing about the user.
use kaleido_application::{ReleaseSource, UpdateError, UpdateObserver};
use kaleido_domain::{Release, Version};
use reqwest::{Client, Response, StatusCode, redirect::Policy};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::Path, time::Duration};

const LATEST: &str = "https://api.github.com/repos/Hey-Kaleido/kaleido/releases/latest";
const FILES: &str = "https://github.com/Hey-Kaleido/kaleido/releases/download/";
/// The service refuses requests without a name.
const AGENT: &str = "Kaleido (https://heykaleido.com)";
const PATIENCE: Duration = Duration::from_secs(30);
const MOST_HOPS: usize = 4;
/// No version is near this size, so a wrong answer cannot fill the disk.
const MOST_BYTES: u64 = 1 << 30;

/// The releases of the public repository.
#[derive(Debug, Clone)]
pub struct GithubReleases {
    latest: String,
    files: String,
}

impl Default for GithubReleases {
    fn default() -> Self {
        Self { latest: LATEST.into(), files: FILES.into() }
    }
}

#[derive(Deserialize)]
struct Published {
    tag_name: String,
    html_url: String,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
    browser_download_url: String,
}

impl GithubReleases {
    /// Versions served by another address, to try an update before it is published.
    pub fn at(server: &str) -> Self {
        Self { latest: format!("{server}/latest"), files: format!("{server}/") }
    }

    async fn get(&self, address: &str, redirects: Policy) -> Result<Response, UpdateError> {
        let is_secure = self.latest.starts_with("https://");
        let builder = Client::builder().user_agent(AGENT).https_only(is_secure).redirect(redirects).connect_timeout(PATIENCE).read_timeout(PATIENCE);
        builder.build().map_err(unreachable)?.get(address).send().await.map_err(unreachable)
    }

    async fn save(&self, release: &Release, place: &Path, observer: &dyn UpdateObserver) -> Result<(), UpdateError> {
        // Files are served from another host, so redirects are followed; the hash decides whether they are right.
        let mut response = self.get(&release.file, Policy::limited(MOST_HOPS)).await?;
        if response.status() != StatusCode::OK {
            return Err(UpdateError::Unreachable);
        }
        let mut file = fs::File::create(place).map_err(|_| UpdateError::NoRoom)?;
        let (mut hash, mut count) = (Sha256::new(), 0);
        while let Some(bytes) = response.chunk().await.map_err(unreachable)? {
            count += bytes.len() as u64;
            if count > release.size {
                return Err(UpdateError::Damaged);
            }
            hash.update(&bytes);
            file.write_all(&bytes).map_err(|_| UpdateError::NoRoom)?;
            if !observer.update_progress(count as f64 / release.size as f64) {
                return Err(UpdateError::Cancelled);
            }
        }
        let hash: String = hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
        if hash == release.sha256 { Ok(()) } else { Err(UpdateError::Damaged) }
    }
}

fn unreachable(_: reqwest::Error) -> UpdateError {
    UpdateError::Unreachable
}

impl ReleaseSource for GithubReleases {
    async fn newer(&self, current: &str, file: &str) -> Result<Option<Release>, UpdateError> {
        let response = self.get(&self.latest, Policy::none()).await?;
        match response.status() {
            StatusCode::OK => {}
            StatusCode::NOT_FOUND => return Ok(None),
            StatusCode::FORBIDDEN | StatusCode::TOO_MANY_REQUESTS => return Err(UpdateError::Busy),
            _ => return Err(UpdateError::Unreachable),
        }
        let latest: Published = response.json().await.map_err(unreachable)?;
        let (Some(version), Some(current)) = (Version::parse(&latest.tag_name), Version::parse(current)) else { return Ok(None) };
        if version <= current {
            return Ok(None);
        }
        let Some(asset) = latest.assets.into_iter().find(|asset| asset.name == file) else { return Ok(None) };
        let sha256 = asset.digest.as_deref().and_then(|digest| digest.strip_prefix("sha256:")).unwrap_or_default().to_ascii_lowercase();
        if sha256.len() != 64 || !(1..=MOST_BYTES).contains(&asset.size) || !asset.browser_download_url.starts_with(&self.files) {
            return Err(UpdateError::Damaged);
        }
        Ok(Some(Release { version: version.to_string(), notes: latest.html_url, file: asset.browser_download_url, size: asset.size, sha256 }))
    }

    async fn download(&self, release: &Release, place: &Path, observer: &dyn UpdateObserver) -> Result<(), UpdateError> {
        let unfinished = place.with_extension("part");
        let result = self.save(release, &unfinished, observer).await;
        if result.is_ok() {
            return fs::rename(&unfinished, place).map_err(|_| UpdateError::NoRoom);
        }
        let _ = fs::remove_file(&unfinished);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::TcpListener, task::JoinHandle};

    const HELLO: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
    const NAME: &str = "Kaleido-macos-arm64.dmg";

    /// Answers one request and returns its text. "SERVER" in the body becomes the address.
    async fn serve(status: &'static str, body: &str) -> (GithubReleases, JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        let body = body.replace("SERVER", &server);
        let request = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let (mut text, mut buffer) = (String::new(), [0; 1024]);
            while !text.contains("\r\n\r\n") {
                let count = stream.read(&mut buffer).await.unwrap();
                text.push_str(&String::from_utf8_lossy(&buffer[..count]));
            }
            let answer = format!("HTTP/1.1 {status}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
            stream.write_all(answer.as_bytes()).await.unwrap();
            text
        });
        (GithubReleases::at(&server), request)
    }

    fn latest(tag: &str, digest: &str, address: &str) -> String {
        format!(r#"{{"tag_name":"{tag}","html_url":"https://example.com/notes","assets":[{{"name":"{NAME}","size":5,"digest":{digest},"browser_download_url":"{address}"}}]}}"#)
    }

    fn right_digest() -> String {
        format!(r#""sha256:{HELLO}""#)
    }

    #[tokio::test]
    async fn a_newer_version_is_offered_and_nothing_personal_is_sent() {
        let (source, request) = serve("200 OK", &latest("v0.10.0", &right_digest(), "SERVER/kaleido.dmg")).await;
        let release = source.newer("0.9.0", NAME).await.unwrap().unwrap();
        assert_eq!((release.version.as_str(), release.size, release.sha256.as_str()), ("0.10.0", 5, HELLO));
        let request = request.await.unwrap();
        assert!(request.starts_with("GET /latest HTTP/1.1") && !request.contains("0.9.0"), "{request}");
    }

    #[tokio::test]
    async fn the_same_or_an_older_version_is_not() {
        for tag in ["v0.9.0", "v0.8.9", "nightly"] {
            let (source, _request) = serve("200 OK", &latest(tag, &right_digest(), "SERVER/kaleido.dmg")).await;
            assert_eq!(source.newer("0.9.0", NAME).await, Ok(None), "{tag}");
        }
        let (source, _request) = serve("200 OK", &latest("v1.0.0", &right_digest(), "SERVER/kaleido.dmg")).await;
        assert_eq!(source.newer("0.9.0", "Kaleido-windows.msi").await, Ok(None));
    }

    #[tokio::test]
    async fn a_file_without_a_hash_or_from_elsewhere_is_refused() {
        for (digest, address) in [("null", "SERVER/kaleido.dmg"), (r#""md5:abc""#, "SERVER/kaleido.dmg"), (&right_digest(), "https://example.com/kaleido.dmg")] {
            let (source, _request) = serve("200 OK", &latest("v1.0.0", digest, address)).await;
            assert_eq!(source.newer("0.9.0", NAME).await, Err(UpdateError::Damaged), "{digest} {address}");
        }
    }

    #[tokio::test]
    async fn absence_and_trouble_are_different() {
        for (status, body, expected) in [
            ("404 Not Found", "{}", Ok(None)), ("403 Forbidden", "{}", Err(UpdateError::Busy)), ("429 Too Many Requests", "{}", Err(UpdateError::Busy)),
            ("500 Internal Server Error", "", Err(UpdateError::Unreachable)), ("200 OK", "<html>", Err(UpdateError::Unreachable)),
            ("302 Found", "", Err(UpdateError::Unreachable)),
        ] {
            let (source, _request) = serve(status, body).await;
            assert_eq!(source.newer("0.9.0", NAME).await, expected, "{status}");
        }
    }

    struct Watcher(Mutex<Vec<f64>>, bool);

    impl UpdateObserver for Watcher {
        fn update_progress(&self, fraction: f64) -> bool {
            self.0.lock().unwrap().push(fraction);
            self.1
        }
    }

    #[tokio::test]
    async fn only_the_published_file_is_kept() {
        for (index, (status, body, goes_on, expected)) in [
            ("200 OK", "hello", true, Ok(())), ("200 OK", "hallo", true, Err(UpdateError::Damaged)), ("200 OK", "hello!", true, Err(UpdateError::Damaged)),
            ("200 OK", "hello", false, Err(UpdateError::Cancelled)), ("404 Not Found", "", true, Err(UpdateError::Unreachable)),
        ].into_iter().enumerate() {
            let folder = std::env::temp_dir().join(format!("kaleido-updates-{}-{index}", std::process::id()));
            fs::create_dir_all(&folder).unwrap();
            let (place, watcher) = (folder.join("kaleido.dmg"), Watcher(Mutex::default(), goes_on));
            let (source, _request) = serve(status, body).await;
            let release = Release { version: "1.0.0".into(), notes: String::new(), file: source.files.clone(), size: 5, sha256: HELLO.into() };
            assert_eq!(source.download(&release, &place, &watcher).await, expected, "{status} {body}");
            assert_eq!(place.exists(), expected.is_ok());
            assert_eq!(fs::read_dir(&folder).unwrap().count(), usize::from(expected.is_ok()));
            fs::remove_dir_all(&folder).unwrap();
        }
    }
}
