//! Asks the user's own, unmodified Claude Code. It signs in by itself; this app never sees its credentials.
use crate::PATIENCE;
use kaleido_application::BrainError;
use kaleido_domain::Prompt;
use serde::Deserialize;
use std::{io::ErrorKind, process::{Output, Stdio}};
use tokio::{io::AsyncWriteExt, process::Command, time::timeout};

/// The user's shell knows where `claude` is and any token exported for it.
#[cfg(not(windows))]
const SCRIPT: &str = "exec claude \"$@\"";
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const NOT_FOUND: i32 = 127;
/// Invisible. Claude Code attaches the file named after an at sign, so the sign must never touch a name.
const JOINER: char = '\u{2060}';
/// One answer: no tools, hooks, servers, commands or saved session.
const ARGUMENTS: &[&str] = &[
    "-p", "--safe-mode", "--tools", "", "--strict-mcp-config", "--disable-slash-commands", "--no-session-persistence", "--permission-prompts", "none",
    "--effort", "low", "--output-format", "json",
];

#[derive(Deserialize)]
struct Outcome {
    is_error: bool,
    #[serde(default)]
    result: String,
    api_error_status: Option<u16>,
}

/// What starts Claude Code. On Windows, the program itself: it already gets the user's variables.
#[cfg(windows)]
pub(crate) fn launcher() -> String {
    "claude".into()
}

/// What starts Claude Code: the user's shell.
#[cfg(not(windows))]
pub(crate) fn launcher() -> String {
    std::env::var("SHELL").ok().filter(|shell| shell.ends_with("/zsh") || shell.ends_with("/bash")).unwrap_or_else(|| "/bin/zsh".into())
}

#[cfg(windows)]
fn command(launcher: &str) -> Command {
    let mut command = Command::new(launcher);
    command.creation_flags(CREATE_NO_WINDOW);
    command
}

#[cfg(not(windows))]
fn command(launcher: &str) -> Command {
    let mut command = Command::new(launcher);
    command.args(["-ilc", SCRIPT, "kaleido"]);
    command
}

pub(crate) async fn complete(prompt: &Prompt, launcher: &str) -> Result<String, BrainError> {
    let options = ["--model", prompt.settings.model(), "--system-prompt", &prompt.instructions];
    let output = run(launcher, &[ARGUMENTS, &options].concat(), &transcript(prompt)).await?;
    read(&output)
}

/// Fails unless Claude Code is installed and signed in. Asks no question.
pub(crate) async fn check(launcher: &str) -> Result<(), BrainError> {
    let output = run(launcher, &["auth", "status"], "").await?;
    if output.status.success() { Ok(()) } else { Err(BrainError::SignedOut) }
}

async fn run(launcher: &str, arguments: &[&str], input: &str) -> Result<Output, BrainError> {
    let failed = |error: std::io::Error| BrainError::Failed(error.to_string());
    let mut child = command(launcher)
        .args(arguments)
        .current_dir(std::env::temp_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| if cfg!(windows) && error.kind() == ErrorKind::NotFound { BrainError::NoAgent } else { failed(error) })?;
    let mut stdin = child.stdin.take();
    let work = async {
        if let Some(pipe) = &mut stdin {
            // A program that is missing closes its input early; its exit code says so.
            pipe.write_all(input.as_bytes()).await.or_else(|error| if error.kind() == ErrorKind::BrokenPipe { Ok(()) } else { Err(error) })?;
        }
        drop(stdin);
        child.wait_with_output().await
    };
    let output = timeout(PATIENCE, work).await.map_err(|_| BrainError::Unreachable)?.map_err(failed)?;
    if output.status.code() == Some(NOT_FOUND) { Err(BrainError::NoAgent) } else { Ok(output) }
}

/// The conversation as one message, because each run starts from nothing.
fn transcript(prompt: &Prompt) -> String {
    let mut text = String::new();
    if !prompt.turns.is_empty() {
        text.push_str("Earlier in this conversation:\n");
        for turn in &prompt.turns {
            text.push_str(&format!("User: {}\nYou: {}\n", turn.question, turn.answer));
        }
        text.push_str("\nThe user now says:\n");
    }
    text.push_str(&prompt.question);
    text.replace('@', &format!("@{JOINER}"))
}

/// The user's shell may print greetings first, so only the last JSON line counts.
fn read(output: &Output) -> Result<String, BrainError> {
    let text = String::from_utf8_lossy(&output.stdout);
    let outcome = text.lines().rev().find_map(|line| serde_json::from_str::<Outcome>(line).ok());
    let Some(outcome) = outcome else { return Err(BrainError::Failed(format!("claude: {}", output.status))) };
    if !outcome.is_error {
        return Ok(outcome.result.replace(JOINER, ""));
    }
    Err(match outcome.api_error_status {
        Some(401 | 403) => BrainError::SignedOut,
        Some(404) => BrainError::NotFound,
        Some(429) => BrainError::LimitReached,
        _ if outcome.result.contains("/login") => BrainError::SignedOut,
        _ if outcome.result.to_lowercase().contains("limit") => BrainError::LimitReached,
        _ => BrainError::Failed(outcome.result),
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use kaleido_domain::{BrainProvider, BrainSettings, Turn};

    /// Asks a script from `fixtures` instead of the user's shell. Linux refuses to run a file that a test has just written.
    async fn ask(shell: &str) -> Result<String, BrainError> {
        let shell = format!("{}/fixtures/{shell}.sh", env!("CARGO_MANIFEST_DIR"));
        let settings = BrainSettings { provider: BrainProvider::ClaudeCode, ..Default::default() };
        let turns = vec![Turn { question: "before".into(), answer: "yes".into() }];
        let prompt = Prompt { settings, instructions: "rules".into(), turns, question: "read @/etc/hosts".into() };
        complete(&prompt, &shell).await
    }

    #[tokio::test]
    async fn file_mentions_never_reach_claude_code() {
        assert!(ask("mention").await.unwrap().ends_with("The user now says: read @/etc/hosts"));
        assert_eq!(ask("raw").await.unwrap(), "safe");
    }

    #[tokio::test]
    async fn no_tools_and_no_saved_session() {
        let seen = ask("arguments").await.unwrap();
        for part in ["--safe-mode", "--tools  --strict-mcp-config", "--no-session-persistence", "--model claude-opus-5-6"] {
            assert!(seen.contains(part), "{part}");
        }
    }

    #[tokio::test]
    async fn problems_are_told_apart() {
        let missing = ask("missing").await;
        assert!(matches!(missing, Err(BrainError::NoAgent)), "{missing:?}");
        let signed_out = ask("signed-out").await;
        assert!(matches!(signed_out, Err(BrainError::SignedOut)), "{signed_out:?}");
        let limit = ask("limit").await;
        assert!(matches!(limit, Err(BrainError::LimitReached)), "{limit:?}");
    }
}

#[cfg(all(test, windows))]
mod windows_tests {
    use super::*;
    use kaleido_domain::{BrainProvider, BrainSettings};

    #[tokio::test]
    async fn a_missing_program_is_told_apart() {
        let missing = check("kaleido-no-such-program").await;
        assert!(matches!(missing, Err(BrainError::NoAgent)), "{missing:?}");
    }

    /// Needs Claude Code installed and signed in, and spends a little of its plan.
    #[tokio::test]
    #[ignore = "asks the real Claude Code"]
    async fn the_real_program_answers() {
        check(&launcher()).await.unwrap();
        let settings = BrainSettings { provider: BrainProvider::ClaudeCode, ..Default::default() };
        let instructions = "Reply with one word.\nNever use \"quotes\".".into();
        let prompt = Prompt { settings, instructions, turns: Vec::new(), question: "Say hello".into() };
        assert!(!complete(&prompt, &launcher()).await.unwrap().is_empty());
    }
}
