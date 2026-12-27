//! Runs inside an agent's hook. Any failure stays silent so the agent keeps its own prompt.
use std::{env, io::{self, ErrorKind, Read, Write}, path::PathBuf};

fn main() {
    let _ = forward();
}

fn forward() -> io::Result<()> {
    let agent = env::args().nth(1).ok_or(ErrorKind::InvalidInput)?;
    let socket = match env::var_os("KALEIDO_SOCKET") {
        Some(path) => PathBuf::from(path),
        None => env::current_exe()?.parent().and_then(|bin| bin.parent()).ok_or(ErrorKind::NotFound)?.join("agents.sock"),
    };
    let mut payload = Vec::new();
    io::stdin().read_to_end(&mut payload)?;
    let mut stream = kaleido_agents::connect(&socket)?;
    stream.write_all(format!("{agent} {}\n", payload.len()).as_bytes())?;
    stream.write_all(&payload)?;
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer)?;
    io::stdout().write_all(&answer)
}
