//! Translates hook JSON to domain types and decisions back to hook JSON.
use serde_json::{Map, Value, json};
use kaleido_domain::{AgentAsk, AgentChange, AgentDecision, AgentEvent, AgentKind, AgentQuestion};

/// A hook payload in domain terms.
#[derive(Debug, Clone, PartialEq)]
pub enum Incoming {
    /// Something to show; nobody waits.
    Event(AgentEvent),
    /// Something to answer; the agent waits.
    Ask(AgentAsk),
}

/// Reads a hook payload of a session called `title`; none when it is irrelevant or malformed.
pub fn parse(kind: AgentKind, payload: &Value, title: Option<String>) -> Option<Incoming> {
    let text = |key: &str| payload[key].as_str().unwrap_or_default();
    let session_id = text("session_id").to_string();
    if session_id.is_empty() {
        return None;
    }
    let project = text("cwd").trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().unwrap_or_default();
    let project = clean(project);
    let title = first_line(&title.unwrap_or_default());
    let tool = clean(text("tool_name"));
    let input = &payload["tool_input"];
    let change = match text("hook_event_name") {
        "PermissionRequest" => {
            return Some(Incoming::Ask(AgentAsk {
                id: 0,
                session_id,
                kind,
                project,
                title,
                detail: describe(&tool, input),
                always_rule: rule_names(payload, kind),
                questions: if tool == "AskUserQuestion" { questions(input) } else { Vec::new() },
                tool,
            }));
        }
        "SessionStart" => AgentChange::Started,
        "UserPromptSubmit" => AgentChange::Working { detail: String::new() },
        "PreToolUse" if matches!(tool.as_str(), "ask_question" | "AskQuestion") => AgentChange::LeftToTerminal { detail: String::new() },
        "PreToolUse" => AgentChange::Working { detail: headline(&tool, input) },
        "Stop" => AgentChange::Finished { detail: first_line(text("last_assistant_message")) },
        "StopFailure" => AgentChange::Failed,
        "Interrupt" => AgentChange::Finished { detail: String::new() },
        "SessionEnd" => AgentChange::Ended,
        _ => return None,
    };
    Some(Incoming::Event(AgentEvent { session_id, kind, project, title, change }))
}

/// Builds the hook's answer. None means "say nothing", which hands the prompt back to the agent.
pub fn render(kind: AgentKind, payload: &Value, decision: &AgentDecision) -> Option<Value> {
    let input = &payload["tool_input"];
    let tool = payload["tool_name"].as_str().unwrap_or_default();
    let mut body = Map::new();
    match decision {
        AgentDecision::AskInTerminal => return None,
        AgentDecision::Deny => {
            body.insert("behavior".into(), "deny".into());
            body.insert("message".into(), "The user rejected this request in Kaleido.".into());
        }
        AgentDecision::Allow | AgentDecision::AllowAlways => {
            if tool == "AskUserQuestion" {
                return None;
            }
            body.insert("behavior".into(), "allow".into());
            if tool == "ExitPlanMode" {
                body.insert("updatedInput".into(), input.clone());
            }
            if *decision == AgentDecision::AllowAlways {
                let rules = allow_rules(payload, kind);
                if rules.is_empty() {
                    return None;
                }
                body.insert("updatedPermissions".into(), Value::Array(rules));
            }
        }
        AgentDecision::Answer { answers } => {
            let asked = input["questions"].as_array()?;
            if tool != "AskUserQuestion" || asked.len() != answers.len() {
                return None;
            }
            let pairs = asked.iter().zip(answers).filter_map(|(q, a)| Some((q["question"].as_str()?.to_string(), Value::from(a.as_str()))));
            let mut updated = input.clone();
            updated["answers"] = Value::Object(pairs.collect());
            body.insert("behavior".into(), "allow".into());
            body.insert("updatedInput".into(), updated);
        }
    }
    Some(json!({ "hookSpecificOutput": { "hookEventName": "PermissionRequest", "decision": body } }))
}

/// Only plain allow rules; a mode change must never hide behind "always".
fn allow_rules(payload: &Value, kind: AgentKind) -> Vec<Value> {
    if !matches!(kind, AgentKind::ClaudeCode | AgentKind::OpenCode) {
        return Vec::new();
    }
    let entries = payload["permission_suggestions"].as_array().into_iter().flatten();
    entries.filter(|e| e["type"] == "addRules" && e["behavior"] == "allow").cloned().collect()
}

fn rule_names(payload: &Value, kind: AgentKind) -> Option<String> {
    let entries = allow_rules(payload, kind);
    let names: Vec<String> = entries
        .iter()
        .flat_map(|e| e["rules"].as_array().into_iter().flatten())
        .map(|rule| {
            let tool = rule["toolName"].as_str().unwrap_or("?");
            clean(&rule["ruleContent"].as_str().map_or_else(|| tool.to_string(), |content| format!("{tool}({content})")))
        })
        .collect();
    (!names.is_empty()).then(|| names.join(", "))
}

fn questions(input: &Value) -> Vec<AgentQuestion> {
    let asked = input["questions"].as_array().into_iter().flatten();
    asked
        .map(|q| AgentQuestion {
            text: clean(q["question"].as_str().unwrap_or_default()),
            options: q["options"].as_array().into_iter().flatten().filter_map(|o| o["label"].as_str().map(str::to_string)).collect(),
            allows_many: q["multiSelect"].as_bool().unwrap_or(false),
        })
        .collect()
}

fn describe(tool: &str, input: &Value) -> String {
    let text = |key: &str| input[key].as_str();
    let full = match tool {
        "Bash" | "apply_patch" => text("command").map(str::to_string),
        "Edit" => match (text("file_path"), text("old_string"), text("new_string")) {
            (Some(path), Some(old), Some(new)) => Some(format!("{path}\n\n{}\n{}", prefixed("- ", old), prefixed("+ ", new))),
            _ => None,
        },
        "Write" => text("file_path").zip(text("content")).map(|(path, content)| format!("{path}\n\n{content}")),
        "ExitPlanMode" => text("plan").map(str::to_string),
        "edit" => text("patch").map(|patch| format!("{}\n\n{patch}", list(&input["resources"]))),
        _ => None,
    };
    clean(&full.unwrap_or_else(|| serde_json::to_string_pretty(input).unwrap_or_default()))
}

fn list(values: &Value) -> String {
    values.as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join("\n")
}

fn prefixed(mark: &str, text: &str) -> String {
    text.lines().map(|line| format!("{mark}{line}")).collect::<Vec<_>>().join("\n")
}

fn headline(tool: &str, input: &Value) -> String {
    let subject = ["description", "toolSummary", "file_path", "path", "command", "pattern", "query", "url"].iter().find_map(|key| input[*key].as_str());
    match subject {
        Some(subject) => first_line(subject),
        None => tool.to_string(),
    }
}

fn first_line(text: &str) -> String {
    let line = clean(text.lines().find(|line| !line.trim().is_empty()).unwrap_or_default().trim());
    if line.chars().count() > 120 { line.chars().take(119).chain(['…']).collect() } else { line }
}

/// Shows invisible and direction-changing characters so text cannot disguise a command.
fn clean(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            let hidden = (c.is_control() && c != '\n' && c != '\t')
                || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}');
            if hidden { format!("\\u{{{:x}}}", c as u32) } else { c.to_string() }.chars().collect::<Vec<_>>()
        })
        .collect()
}
