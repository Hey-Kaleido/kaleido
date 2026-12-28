//! Finds the name an agent gave to a session, in the files the agent keeps.
use serde_json::Value;
use std::{fs::File, io::{self, Read, Seek, SeekFrom}, path::Path};
use kaleido_domain::AgentKind;

/// Agents write the name again as they work, so it is always near the end.
const TAIL: u64 = 256 * 1024;

/// The session's name; none when the agent has not chosen one or its files changed shape.
pub fn title(kind: AgentKind, payload: &Value) -> Option<String> {
    let id = payload["session_id"].as_str()?;
    let transcript = || payload["transcript_path"].as_str().map(Path::new);
    let title = match kind {
        AgentKind::Cursor | AgentKind::Antigravity | AgentKind::OpenCode => payload["title"].as_str().map(str::to_string),
        AgentKind::ClaudeCode => {
            let tail = tail(transcript()?).ok()?;
            // A name the user typed wins over a generated one.
            last(&tail, |r| r["type"] == "custom-title" && r["sessionId"] == id, "customTitle")
                .or_else(|| last(&tail, |r| r["type"] == "ai-title" && r["sessionId"] == id, "aiTitle"))
        }
        AgentKind::Codex => {
            let root = transcript()?.ancestors().find(|folder| folder.ends_with("sessions"))?.parent()?;
            last(&tail(&root.join("session_index.jsonl")).ok()?, |r| r["id"] == id, "thread_name")
        }
    }?;
    let title = title.lines().find(|line| !line.trim().is_empty())?.split_whitespace().collect::<Vec<_>>().join(" ");
    (!title.is_empty()).then_some(title)
}

fn last(lines: &str, matches: impl Fn(&Value) -> bool, key: &str) -> Option<String> {
    let mut named = lines.lines().rev().filter(|line| line.contains(key)).filter_map(|line| serde_json::from_str::<Value>(line).ok());
    named.find(|record| matches(record))?[key].as_str().map(str::to_string)
}

fn tail(path: &Path) -> io::Result<String> {
    if !path.metadata()?.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut file = File::open(path)?;
    let start = file.metadata()?.len().saturating_sub(TAIL);
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::new();
    file.take(TAIL).read_to_end(&mut bytes)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}
