//! Finds the Discord app that is open.
use kaleido_application::CallError;

const MOST_CLIENTS: u8 = 10;

#[cfg(unix)]
pub(crate) async fn open() -> Result<tokio::net::UnixStream, CallError> {
    let folders = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"].into_iter().filter_map(std::env::var_os).chain(["/tmp".into()]);
    for folder in folders {
        for number in 0..MOST_CLIENTS {
            let path = std::path::Path::new(&folder).join(format!("discord-ipc-{number}"));
            if let Ok(stream) = tokio::net::UnixStream::connect(path).await {
                return Ok(stream);
            }
        }
    }
    Err(CallError::NotRunning)
}

#[cfg(windows)]
pub(crate) async fn open() -> Result<tokio::net::windows::named_pipe::NamedPipeClient, CallError> {
    let pipe = |number: u8| tokio::net::windows::named_pipe::ClientOptions::new().open(format!(r"\\.\pipe\discord-ipc-{number}"));
    (0..MOST_CLIENTS).find_map(|number| pipe(number).ok()).ok_or(CallError::NotRunning)
}
