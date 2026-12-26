//! Runs inside an agent's hook. Any failure stays silent so the agent keeps its own prompt.
#[cfg(unix)]
fn main() {
    let _ = forward();
}

#[cfg(unix)]
fn forward() -> std::io::Result<()> {
    use std::{env, io::{self, ErrorKind, Read, Write}, os::unix::net::UnixStream, path::PathBuf, time::Duration};

    let agent = env::args().nth(1).ok_or(ErrorKind::InvalidInput)?;
    let socket = match env::var_os("KALEIDO_SOCKET") {
        Some(path) => PathBuf::from(path),
        None => env::current_exe()?.parent().and_then(|bin| bin.parent()).ok_or(ErrorKind::NotFound)?.join("agents.sock"),
    };
    let mut payload = Vec::new();
    io::stdin().read_to_end(&mut payload)?;
    let mut stream = UnixStream::connect(socket)?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    stream.set_read_timeout(Some(Duration::from_secs(290)))?;
    stream.write_all(format!("{agent} {}\n", payload.len()).as_bytes())?;
    stream.write_all(&payload)?;
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer)?;
    io::stdout().write_all(&answer)
}

#[cfg(not(unix))]
fn main() {}
