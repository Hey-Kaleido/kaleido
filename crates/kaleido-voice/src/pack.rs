//! The files of the voice: where they come from and how they are checked.
use kaleido_application::{VoiceError, VoicePackObserver};
use reqwest::{Client, StatusCode, redirect::Policy};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, io::Write, path::Path, sync::LazyLock, time::Duration};

include!(concat!(env!("OUT_DIR"), "/packs.rs"));

const AGENT: &str = concat!("Kaleido/", env!("CARGO_PKG_VERSION"), " (https://heykaleido.com)");
const PATIENCE: Duration = Duration::from_secs(30);
const MOST_HOPS: usize = 4;

/// Programs that can read a voice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Engine {
    Supertonic,
    Qwen3,
    Voxcpm2,
}

/// One file and what it must contain.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Part {
    pub(crate) path: String,
    pub(crate) size: u64,
    pub(crate) sha256: String,
}

/// A voice that can be downloaded, as described in `locale/voices`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VoicePack {
    /// Unique, and the name of its folder.
    pub id: String,
    /// Name shown to the user.
    pub name: String,
    /// Who made it.
    pub author: String,
    /// Name of its license.
    pub license: String,
    /// Where the license can be read.
    pub license_url: String,
    /// Languages it speaks, as two letters.
    pub languages: Vec<String>,
    /// Names of its speakers. The first one is the default.
    pub voices: Vec<String>,
    /// What people see for each speaker, in the same order.
    #[serde(default)]
    pub names: Vec<String>,
    /// Place in the list; the first installed voice that speaks a language is the one that is heard.
    pub rank: u8,
    /// Whether a better one replaces it, so only who already has it sees it.
    #[serde(default)]
    pub is_retired: bool,
    /// Whether it can laugh and sigh.
    #[serde(default)]
    pub reacts: bool,
    /// Samples per second of what it says.
    pub sample_rate: u32,
    /// How each speaker sounds, in English and in the same order. Only for engines that read a description.
    #[serde(default)]
    pub(crate) styles: Vec<String>,
    /// What a described speaker says once in each language, to be recognized afterwards.
    #[serde(default)]
    pub(crate) samples: BTreeMap<String, String>,
    pub(crate) engine: Engine,
    pub(crate) source: String,
    pub(crate) files: Vec<Part>,
}

impl VoicePack {
    /// What people see for a speaker.
    pub fn name_of<'a>(&'a self, voice: &'a str) -> &'a str {
        let place = self.voices.iter().position(|known| known == voice);
        place.and_then(|place| self.names.get(place)).map_or(voice, String::as_str)
    }

    /// Whether it needs the helper of the app for Macs with Apple silicon.
    pub fn needs_helper(&self) -> bool {
        self.engine != Engine::Supertonic
    }

    /// Size of the download in bytes.
    pub fn size(&self) -> u64 {
        self.files.iter().map(|part| part.size).sum()
    }
}

/// The voices that any computer can use, best first.
pub fn packs() -> impl Iterator<Item = &'static VoicePack> {
    all_packs().iter().filter(|pack| !pack.needs_helper())
}

/// Every voice, best first. The files are part of the program, so the tests find a mistake in them.
pub fn all_packs() -> &'static [VoicePack] {
    static ALL: LazyLock<Vec<VoicePack>> = LazyLock::new(|| {
        let mut all: Vec<VoicePack> = PACKS.iter().map(|text| toml::from_str(text).unwrap_or_else(|error| panic!("{error}"))).collect();
        all.sort_by_key(|pack| pack.rank);
        all
    });
    &ALL
}

pub(crate) fn is_ready(files: &[Part], folder: &Path) -> bool {
    files.iter().all(|part| has(folder, part))
}

/// A file only gets its final name after it was checked.
fn has(folder: &Path, part: &Part) -> bool {
    fs::metadata(folder.join(&part.path)).is_ok_and(|file| file.len() == part.size)
}

pub(crate) fn remove(folder: &Path) -> Result<(), VoiceError> {
    if folder.exists() { fs::remove_dir_all(folder).map_err(|_| VoiceError::NoRoom) } else { Ok(()) }
}

pub(crate) async fn download(source: &str, files: &[Part], folder: &Path, observer: &dyn VoicePackObserver) -> Result<(), VoiceError> {
    // Files are served from another host, so redirects are followed; the hash decides whether they are right.
    let builder = Client::builder().user_agent(AGENT).redirect(Policy::limited(MOST_HOPS)).connect_timeout(PATIENCE).read_timeout(PATIENCE);
    let client = builder.build().map_err(|_| VoiceError::Unreachable)?;
    let total: u64 = files.iter().map(|part| part.size).sum();
    let mut done: u64 = files.iter().filter(|part| has(folder, part)).map(|part| part.size).sum();
    for part in files.iter().filter(|part| !has(folder, part)) {
        let place = folder.join(&part.path);
        let unfinished = place.with_extension("part");
        fs::create_dir_all(place.parent().unwrap_or(folder)).map_err(|_| VoiceError::NoRoom)?;
        let result = fetch(&client, source, part, &unfinished, |count| observer.voice_progress((done + count) as f64 / total as f64)).await;
        if let Err(error) = result {
            let _ = fs::remove_file(&unfinished);
            return Err(error);
        }
        fs::rename(&unfinished, &place).map_err(|_| VoiceError::NoRoom)?;
        done += part.size;
    }
    Ok(())
}

/// `advance` receives the bytes so far, and says whether to go on.
async fn fetch(client: &Client, source: &str, part: &Part, place: &Path, advance: impl Fn(u64) -> bool) -> Result<(), VoiceError> {
    let unreachable = |_: reqwest::Error| VoiceError::Unreachable;
    let mut response = client.get(format!("{source}/{}", part.path)).send().await.map_err(unreachable)?;
    if response.status() != StatusCode::OK {
        return Err(VoiceError::Unreachable);
    }
    let mut file = fs::File::create(place).map_err(|_| VoiceError::NoRoom)?;
    let (mut hash, mut count) = (Sha256::new(), 0);
    while let Some(bytes) = response.chunk().await.map_err(unreachable)? {
        count += bytes.len() as u64;
        if count > part.size {
            return Err(VoiceError::Damaged);
        }
        hash.update(&bytes);
        file.write_all(&bytes).map_err(|_| VoiceError::NoRoom)?;
        if !advance(count) {
            return Err(VoiceError::Cancelled);
        }
    }
    let hash: String = hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
    if hash == part.sha256 { Ok(()) } else { Err(VoiceError::Damaged) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{path::PathBuf, sync::{Mutex, atomic::{AtomicU32, Ordering}}};
    use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::TcpListener};

    fn part() -> Part {
        Part { path: "a/b.txt".into(), size: 5, sha256: "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824".into() }
    }

    #[test]
    fn every_pack_is_pinned_and_stays_in_its_folder() {
        let is_plain = |text: &str| !text.is_empty() && text.chars().all(|letter| letter.is_ascii_alphanumeric() || "-_.".contains(letter)) && !text.starts_with('.');
        let mut ids: Vec<_> = all_packs().iter().map(|pack| &pack.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), all_packs().len());
        assert!(!all_packs()[0].is_retired);
        for pack in all_packs() {
            assert!(is_plain(&pack.id) && !pack.voices.is_empty() && !pack.languages.is_empty(), "{}", pack.id);
            assert!(pack.source.starts_with("https://") && pack.license_url.starts_with("https://"), "{}", pack.id);
            let revision = pack.source.rsplit('/').next().unwrap_or_default();
            assert!(revision.len() >= 40 && revision.chars().all(|letter| letter.is_ascii_hexdigit()), "{} must name an exact revision", pack.id);
            assert!(pack.names.is_empty() || pack.names.len() == pack.voices.len(), "{}", pack.id);
            assert!(!pack.needs_helper() || pack.styles.len() == pack.voices.len(), "{} must describe its speakers", pack.id);
            assert!(pack.engine != Engine::Voxcpm2 || pack.languages.iter().all(|code| pack.samples.contains_key(code)), "{} needs a sample in each language", pack.id);
            for file in &pack.files {
                assert!(file.path.split('/').all(is_plain) && file.size > 0 && file.sha256.len() == 64, "{}: {}", pack.id, file.path);
            }
            // The card of the model names the license when its author publishes no file with it.
            let license = if pack.license == "Apache-2.0" { "README.md" } else { "LICENSE" };
            assert!(pack.files.iter().any(|file| file.path == license), "{} must bring its license", pack.id);
        }
    }

    struct Watcher(Mutex<Vec<f64>>, bool);

    impl VoicePackObserver for Watcher {
        fn voice_progress(&self, fraction: f64) -> bool {
            self.0.lock().unwrap().push(fraction);
            self.1
        }
    }

    fn folder() -> PathBuf {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        std::env::temp_dir().join(format!("kaleido-voice-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed)))
    }

    async fn serve(body: &'static str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let source = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let _ = stream.read(&mut [0; 2048]).await.unwrap();
            let answer = format!("HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
            stream.write_all(answer.as_bytes()).await.unwrap();
        });
        source
    }

    #[tokio::test]
    async fn a_right_file_is_kept_and_not_asked_for_again() {
        let (folder, watcher) = (folder(), Watcher(Mutex::default(), true));
        let source = serve("hello").await;
        download(&source, &[part()], &folder, &watcher).await.unwrap();
        assert_eq!(watcher.0.lock().unwrap().last(), Some(&1.0));
        assert_eq!(fs::read_to_string(folder.join("a/b.txt")).unwrap(), "hello");
        download("http://127.0.0.1:1", &[part()], &folder, &watcher).await.unwrap();
        remove(&folder).unwrap();
        assert!(!folder.exists());
    }

    #[tokio::test]
    async fn a_changed_or_cancelled_file_is_never_kept() {
        for (body, goes_on, expected) in [("hallo", true, VoiceError::Damaged), ("hello!", true, VoiceError::Damaged), ("hello", false, VoiceError::Cancelled)] {
            let folder = folder();
            let result = download(&serve(body).await, &[part()], &folder, &Watcher(Mutex::default(), goes_on)).await;
            assert_eq!(result, Err(expected), "{body}");
            assert_eq!(fs::read_dir(folder.join("a")).unwrap().count(), 0);
            remove(&folder).unwrap();
        }
    }
}
