//! Talks to the program that speaks with the large voices. It keeps the model in memory, so it is closed when it is not used.
use crate::pack::Engine;
use kaleido_application::VoiceError;
use serde::Serialize;
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    sync::{Mutex, MutexGuard, PoisonError},
    thread,
    time::{Duration, Instant},
};

/// A model takes a few gigabytes, so it does not stay for long.
const REST: Duration = Duration::from_secs(90);
const LOOK: Duration = Duration::from_secs(15);
/// The count that means it could not speak.
const FAILURE: u32 = u32::MAX;
/// Nothing that is said lasts longer than five minutes.
const LONGEST: u32 = 48_000 * 60 * 5;

/// What is said and by whom.
#[derive(Serialize)]
pub(crate) struct Request<'a> {
    pub(crate) engine: Engine,
    pub(crate) folder: &'a Path,
    pub(crate) text: &'a str,
    pub(crate) language: &'a str,
    pub(crate) voice: &'a str,
    pub(crate) style: &'a str,
    pub(crate) sample: &'a str,
}

struct Running {
    program: PathBuf,
    child: Child,
    input: ChildStdin,
    output: ChildStdout,
    used: Instant,
}

impl Running {
    fn start(program: &Path) -> Option<Self> {
        let mut child = Command::new(program).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
        let (input, output) = (child.stdin.take()?, child.stdout.take()?);
        Some(Self { program: program.to_owned(), child, input, output, used: Instant::now() })
    }

    /// None when the program broke. An inner None says that it could not speak this time.
    fn ask(&mut self, line: &[u8]) -> Option<Option<Vec<f32>>> {
        self.input.write_all(line).and_then(|()| self.input.flush()).ok()?;
        let mut count = [0; 4];
        self.output.read_exact(&mut count).ok()?;
        let count = match u32::from_le_bytes(count) {
            FAILURE => return Some(None),
            count if count > LONGEST => return None,
            count => count,
        };
        let mut bytes = vec![0; count as usize * 4];
        self.output.read_exact(&mut bytes).ok()?;
        self.used = Instant::now();
        let samples = bytes.as_chunks().0.iter().map(|part| f32::from_le_bytes(*part).clamp(-1.0, 1.0));
        Some(Some(samples.collect()))
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn running() -> MutexGuard<'static, Option<Running>> {
    static RUNNING: Mutex<Option<Running>> = Mutex::new(None);
    RUNNING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Returns mono samples from -1 to 1.
pub(crate) fn say(program: &Path, request: &Request) -> Result<Vec<f32>, VoiceError> {
    let mut line = serde_json::to_vec(request).map_err(|_| VoiceError::Damaged)?;
    line.push(b'\n');
    let mut place = running();
    if place.as_ref().is_none_or(|running| running.program != program) {
        *place = Some(Running::start(program).ok_or(VoiceError::NotReady)?);
        thread::spawn(rest);
    }
    let answer = place.as_mut().and_then(|running| running.ask(&line));
    if answer.is_none() {
        *place = None;
    }
    answer.flatten().ok_or(VoiceError::Damaged)
}

/// Closes the program and gives its memory back.
pub(crate) fn stop() {
    *running() = None;
}

/// Waits until nobody speaks for a while.
fn rest() {
    loop {
        thread::sleep(LOOK);
        let mut place = running();
        match &*place {
            Some(running) if running.used.elapsed() < REST => {}
            _ => {
                *place = None;
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn a_program_that_answers_is_heard_and_one_that_breaks_is_not() {
        use std::os::unix::fs::PermissionsExt;
        let folder = std::env::temp_dir().join(format!("kaleido-helper-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let program = |name: &str, answer: &str| {
            let path = folder.join(name);
            std::fs::write(&path, format!("#!/bin/sh\nwhile read -r line; do {answer}; done\n")).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
            path
        };
        let request = Request { engine: Engine::Qwen3, folder: &folder, text: "Hola", language: "es", voice: "v", style: "", sample: "" };
        // Two samples, one half and minus one.
        let good = program("good", r"printf '\002\000\000\000\000\000\000\077\000\000\200\277'");
        assert_eq!(say(&good, &request), Ok(vec![0.5, -1.0]));
        assert_eq!(say(&good, &request), Ok(vec![0.5, -1.0]));
        assert_eq!(say(&program("refuses", r"printf '\377\377\377\377'"), &request), Err(VoiceError::Damaged));
        assert_eq!(say(&program("breaks", "exit 1"), &request), Err(VoiceError::Damaged));
        assert_eq!(say(&folder.join("missing"), &request), Err(VoiceError::NotReady));
        stop();
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
