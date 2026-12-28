//! Rewrites every agent's payload to the one shape the protocol reads.
use serde_json::{Value, json};
use kaleido_domain::AgentKind;

/// Claude Code, Codex and Kaleido's OpenCode plugin already use the common shape.
pub fn translate(kind: AgentKind, payload: Value) -> Value {
    match kind {
        AgentKind::ClaudeCode | AgentKind::Codex | AgentKind::OpenCode => payload,
        AgentKind::Cursor => cursor(&payload),
        AgentKind::Antigravity => antigravity(&payload),
    }
}

fn cursor(payload: &Value) -> Value {
    let event = match payload["hook_event_name"].as_str().unwrap_or_default() {
        "sessionStart" => "SessionStart",
        "beforeSubmitPrompt" => "UserPromptSubmit",
        "preToolUse" => "PreToolUse",
        "sessionEnd" => "SessionEnd",
        "stop" => match payload["status"].as_str() {
            Some("error") => "StopFailure",
            Some("aborted") => "Interrupt",
            _ => "Stop",
        },
        _ => "",
    };
    json!({
        "session_id": payload["conversation_id"], "cwd": payload["workspace_roots"][0], "hook_event_name": event,
        "tool_name": payload["tool_name"], "tool_input": payload["tool_input"], "title": payload["prompt"],
    })
}

fn antigravity(payload: &Value) -> Value {
    let root = &payload["rootConversationId"];
    let is_subagent = root.as_str().is_some_and(|root| !root.is_empty() && *root != payload["conversationId"]);
    let event = match payload["hookEventName"].as_str().unwrap_or_default() {
        "SessionStart" if !is_subagent => "SessionStart",
        "PreInvocation" if payload["invocationNum"] == 0 && !is_subagent => "UserPromptSubmit",
        "PreToolUse" => "PreToolUse",
        "Stop" if is_subagent => "",
        // Background work is still running, so the turn is not over for the user.
        "Stop" if payload["fullyIdle"] == false => "UserPromptSubmit",
        "Stop" => match payload["terminationReason"].as_str() {
            Some("ERROR") => "StopFailure",
            Some("USER_CANCELED") => "Interrupt",
            _ => "Stop",
        },
        _ => "",
    };
    let cwd = payload["workspacePaths"].get(0).unwrap_or(&payload["cwd"]);
    json!({
        "session_id": if is_subagent { root } else { &payload["conversationId"] }, "cwd": cwd, "hook_event_name": event,
        "tool_name": payload["toolCall"]["name"], "tool_input": payload["toolCall"]["args"],
        "title": if is_subagent { &Value::Null } else { &payload["lastUserInput"] },
    })
}
