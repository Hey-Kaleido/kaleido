//! Asks the user's own, unmodified Claude Code. It signs in by itself; this app never sees its credentials.
use crate::PATIENCE;
use kaleido_application::BrainError;
use kaleido_domain::Prompt;
use serde::Deserialize;
use std::{io::ErrorKind, process::{Output, Stdio}};
use tokio::{io::AsyncWriteExt, process::Command, time::timeout};

/// The user's shell knows where `claude` is and any token exported for it.
const SCRIPT: &str = "exec claude \"$@\"";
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

pub(crate) fn shell() -> String {
    std::env::var("SHELL").ok().filter(|shell| shell.ends_with("/zsh") || shell.ends_with("/bash")).unwrap_or_else(|| "/bin/zsh".into())
}

pub(crate) async fn complete(prompt: &Prompt, shell: &str) -> Result<String, BrainError> {
    let options = ["--model", prompt.settings.model(), "--system-prompt", &prompt.instructions];
    let output = run(shell, &[ARGUMENTS, &options].concat(), &transcript(prompt)).await?;
    read(&output)
}

/// Fails unless Claude Code is installed and signed in. Asks no question.
pub(crate) async fn check(shell: &str) -> Result<(), BrainError> {
    let output = run(shell, &["auth", "status"], "").await?;
    if output.status.success() { Ok(()) } else { Err(BrainError::SignedOut) }
}

async fn run(shell: &str, arguments: &[&str], input: &str) -> Result<Output, BrainError> {
    let failed = |error: std::io::Error| BrainError::Failed(error.to_string());
    let mut child = Command::new(shell)
        .args(["-ilc", SCRIPT, "kaleido"])
        .args(arguments)
        .current_dir(std::env::temp_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(failed)?;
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
    use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf};

    /// A shell that runs this script instead of Claude Code.
    fn fake(name: &str, script: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("kaleido-shell-{name}-{}", std::process::id()));
        fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        path
    }

    async fn ask(name: &str, script: &str) -> Result<String, BrainError> {
        let shell = fake(name, script);
        let settings = BrainSettings { provider: BrainProvider::ClaudeCode, ..Default::default() };
        let turns = vec![Turn { question: "before".into(), answer: "yes".into() }];
        let prompt = Prompt { settings, instructions: "rules".into(), turns, question: "read @/etc/hosts".into() };
        let answer = complete(&prompt, shell.to_str().unwrap()).await;
        fs::remove_file(shell).unwrap();
        answer
    }

    #[tokio::test]
    async fn file_mentions_never_reach_claude_code() {
        let seen = ask("mention", r#"input=$(cat | tr '\n' ' '); echo Welcome; printf '{"is_error":false,"result":"%s"}\n' "$input""#).await;
        assert!(seen.unwrap().ends_with("The user now says: read @/etc/hosts"));
        let raw = ask("raw", r#"cat | grep -q '@/' && r=leaked || r=safe; printf '{"is_error":false,"result":"%s"}\n' $r"#).await;
        assert_eq!(raw.unwrap(), "safe");
    }

    #[tokio::test]
    async fn no_tools_and_no_saved_session() {
        let seen = ask("arguments", r#"cat > /dev/null; printf '{"is_error":false,"result":"%s"}\n' "$(echo "$*" | tr -d '"')""#).await.unwrap();
        for part in ["--safe-mode", "--tools  --strict-mcp-config", "--no-session-persistence", "--model claude-opus-5-6"] {
            assert!(seen.contains(part), "{part}");
        }
    }

    #[tokio::test]
    async fn problems_are_told_apart() {
        assert!(matches!(ask("missing", "exit 127").await, Err(BrainError::NoAgent)));
        let signed_out = r#"cat > /dev/null; echo '{"is_error":true,"result":"Not logged in · Please run /login"}'; exit 1"#;
        assert!(matches!(ask("login", signed_out).await, Err(BrainError::SignedOut)));
        let limit = r#"cat > /dev/null; echo '{"is_error":true,"result":"x","api_error_status":429}'; exit 1"#;
        assert!(matches!(ask("limit", limit).await, Err(BrainError::LimitReached)));
    }
}
