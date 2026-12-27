//! The files of the voice: where they come from and how they are checked.
use kaleido_application::{VoiceError, VoicePackObserver};
use reqwest::{Client, StatusCode, redirect::Policy};
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::Path, time::Duration};

/// One exact revision, so the files can never change.
pub(crate) const SOURCE: &str = "https://huggingface.co/Supertone/supertonic-2/resolve/75e6727618a02f323c720cba9478152d4bc16ca4";
const AGENT: &str = concat!("Kaleido/", env!("CARGO_PKG_VERSION"), " (https://heykaleido.com)");
const PATIENCE: Duration = Duration::from_secs(30);
const MOST_HOPS: usize = 4;

/// One file and what it must contain.
pub(crate) struct Part {
    pub(crate) path: &'static str,
    pub(crate) size: u64,
    pub(crate) sha256: &'static str,
}

/// The license travels with the model, as it asks.
pub(crate) const FILES: &[Part] = &[
    Part { path: "LICENSE", size: 15_007, sha256: "0d944a9110fed9a9602d60e0423a272903e7bd21ab060490774efc77c2275e9f" },
    Part { path: "onnx/duration_predictor.onnx", size: 1_521_526, sha256: "6d556b3691165c364be91dc0bd894656b5949f5acd2750d8ec2f954010845011" },
    Part { path: "onnx/text_encoder.onnx", size: 27_431_318, sha256: "dd5f535ed629f7df86071043e15f541ce1b2ab7f1bdbce4c7892b307bca79fa3" },
    Part { path: "onnx/unicode_indexer.json", size: 262_196, sha256: "b7662a73a0703f43b97c0f2e089f8e8325e26f5d841aca393b5a54c509c92df1" },
    Part { path: "onnx/vector_estimator.onnx", size: 132_471_364, sha256: "105e9d66fd8756876b210a6b4aa03fc393b1eaca3a8dadcc8d9a3bc785c86a35" },
    Part { path: "onnx/vocoder.onnx", size: 101_405_066, sha256: "19bd51f47a186069c752403518a40f7ea4c647455056d2511f7249691ecddf7c" },
    Part { path: "voice_styles/F1.json", size: 420_050, sha256: "6106950ebeb8a5da29ea22075f605db659cd07dbc288a68292543d9129aa250f" },
    Part { path: "voice_styles/F2.json", size: 420_293, sha256: "8b97feb16d79ac0447136796708feac5f83dbabe92a5be1168212653c38729ae" },
    Part { path: "voice_styles/F3.json", size: 419_887, sha256: "7eda5bccb4e6eb7f228fa182462d5fcf982d77628234603599027f0734d70c29" },
    Part { path: "voice_styles/F4.json", size: 419_642, sha256: "e056fc2bee393edc8bff761eb28f33fb461e8dad828c3b05348a010ac1b7bb79" },
    Part { path: "voice_styles/F5.json", size: 419_709, sha256: "ce7645ad7e3c13cca04e0d62bf890ef9ac401988005ba8f5e9c9b59257bc6931" },
    Part { path: "voice_styles/M1.json", size: 420_510, sha256: "a04c823cbda6dd1c7de131ec68fea83bbb70d7f29d61623304eb871e3b83b5a1" },
    Part { path: "voice_styles/M2.json", size: 420_285, sha256: "7ddd07bf873a3fd67d09ef4e8293b486beb658158b47e371166198e4c6926072" },
    Part { path: "voice_styles/M3.json", size: 420_005, sha256: "e8e77a56459e4dc8cdfeb88e6f778dc9a0adf22e1184414f4b0e82a5d1edbe72" },
    Part { path: "voice_styles/M4.json", size: 419_957, sha256: "95322725e4d25d9ed4e7dcccbf0f3726b0e9a2471d876b7942373218dbd30174" },
    Part { path: "voice_styles/M5.json", size: 419_619, sha256: "be52f82327da63ff18481ce2dd8060c7df432e0168d748745ef3e21b92d706a5" },
];

pub(crate) const fn total() -> u64 {
    let (mut sum, mut index) = (0, 0);
    while index < FILES.len() {
        sum += FILES[index].size;
        index += 1;
    }
    sum
}

pub(crate) fn is_ready(folder: &Path) -> bool {
    FILES.iter().all(|part| has(folder, part))
}

/// A file only gets its final name after it was checked.
fn has(folder: &Path, part: &Part) -> bool {
    fs::metadata(folder.join(part.path)).is_ok_and(|file| file.len() == part.size)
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
        let place = folder.join(part.path);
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

    const PART: Part = Part { path: "a/b.txt", size: 5, sha256: "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824" };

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
        download(&source, &[PART], &folder, &watcher).await.unwrap();
        assert_eq!(watcher.0.lock().unwrap().last(), Some(&1.0));
        assert_eq!(fs::read_to_string(folder.join("a/b.txt")).unwrap(), "hello");
        download("http://127.0.0.1:1", &[PART], &folder, &watcher).await.unwrap();
        remove(&folder).unwrap();
        assert!(!folder.exists());
    }

    #[tokio::test]
    async fn a_changed_or_cancelled_file_is_never_kept() {
        for (body, goes_on, expected) in [("hallo", true, VoiceError::Damaged), ("hello!", true, VoiceError::Damaged), ("hello", false, VoiceError::Cancelled)] {
            let folder = folder();
            let result = download(&serve(body).await, &[PART], &folder, &Watcher(Mutex::default(), goes_on)).await;
            assert_eq!(result, Err(expected), "{body}");
            assert_eq!(fs::read_dir(folder.join("a")).unwrap().count(), 0);
            remove(&folder).unwrap();
        }
    }
}
