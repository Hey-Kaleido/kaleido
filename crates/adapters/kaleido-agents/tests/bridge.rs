//! Real hook processes talking to a real server.
use serde_json::{Value, json};
use std::{fs, io::Write, path::Path, process::{Child, Command, Stdio}, sync::Arc, thread, time::{Duration, Instant}};
use kaleido_agents::{AgentServer, Integration, System};
use kaleido_domain::{AgentDecision, AgentKind, AgentStatus};

fn hook(socket: &Path, agent: &str, payload: &Value) -> Child {
    let mut child = Command::new(env!("CARGO_BIN_EXE_kaleido-hook"))
        .arg(agent)
        .env("KALEIDO_SOCKET", socket)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(payload.to_string().as_bytes()).unwrap();
    child
}

fn output(child: Child) -> Value {
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    if output.stdout.is_empty() { Value::Null } else { serde_json::from_slice(&output.stdout).unwrap() }
}

#[track_caller]
fn until(check: impl Fn() -> bool) {
    let start = Instant::now();
    while !check() {
        assert!(start.elapsed() < Duration::from_secs(5), "timed out");
        thread::sleep(Duration::from_millis(10));
    }
}

fn bash(command: &str) -> Value {
    json!({
        "session_id": "s1", "cwd": "/Users/me/shop", "hook_event_name": "PermissionRequest",
        "tool_name": "Bash", "tool_input": { "command": command },
        "permission_suggestions": [
            { "type": "addRules", "behavior": "allow", "destination": "localSettings", "rules": [{ "toolName": "Bash", "ruleContent": "npm test" }] },
            { "type": "setMode", "mode": "acceptEdits", "destination": "session" }
        ]
    })
}

#[test]
fn a_permission_waits_for_the_decision() {
    let folder = tempfile::tempdir().unwrap();
    let socket = folder.path().join("a.sock");
    let server = AgentServer::start(&socket, Arc::new(|| {})).unwrap();

    for (decision, behavior) in [(AgentDecision::Allow, "allow"), (AgentDecision::Deny, "deny")] {
        let child = hook(&socket, "claude", &bash("npm test"));
        until(|| !server.asks().is_empty());
        let ask = server.asks().remove(0);
        assert_eq!((ask.project.as_str(), ask.detail.as_str()), ("shop", "npm test"));
        assert_eq!(server.sessions()[0].status, AgentStatus::NeedsYou);
        server.decide(ask.id, decision);
        assert_eq!(output(child)["hookSpecificOutput"]["decision"]["behavior"], behavior);
        assert!(server.asks().is_empty());
    }
}

#[test]
fn always_adds_the_rule_but_never_a_mode_change() {
    let folder = tempfile::tempdir().unwrap();
    let socket = folder.path().join("a.sock");
    let server = AgentServer::start(&socket, Arc::new(|| {})).unwrap();
    let child = hook(&socket, "claude", &bash("npm test"));
    until(|| !server.asks().is_empty());
    let ask = server.asks().remove(0);
    assert_eq!(ask.always_rule.as_deref(), Some("Bash(npm test)"));
    server.decide(ask.id, AgentDecision::AllowAlways);
    let granted = output(child)["hookSpecificOutput"]["decision"]["updatedPermissions"].clone();
    assert_eq!(granted.as_array().unwrap().len(), 1);
    assert_eq!(granted[0]["type"], "addRules");
}

#[test]
fn silence_hands_the_prompt_back() {
    let folder = tempfile::tempdir().unwrap();
    let socket = folder.path().join("a.sock");
    assert_eq!(output(hook(&socket, "claude", &bash("ls"))), Value::Null);

    let server = AgentServer::start(&socket, Arc::new(|| {})).unwrap();
    let child = hook(&socket, "codex", &bash("ls"));
    until(|| !server.asks().is_empty());
    server.decide(server.asks()[0].id, AgentDecision::AskInTerminal);
    assert_eq!(server.sessions()[0].status, AgentStatus::InTerminal);
    assert_eq!(output(child), Value::Null);
}

#[test]
fn a_killed_hook_withdraws_its_request() {
    let folder = tempfile::tempdir().unwrap();
    let socket = folder.path().join("a.sock");
    let server = AgentServer::start(&socket, Arc::new(|| {})).unwrap();
    let mut child = hook(&socket, "claude", &bash("ls"));
    until(|| !server.asks().is_empty());
    child.kill().unwrap();
    child.wait().unwrap();
    until(|| server.asks().is_empty());
}

#[test]
fn questions_are_answered_in_order() {
    let folder = tempfile::tempdir().unwrap();
    let socket = folder.path().join("a.sock");
    let server = AgentServer::start(&socket, Arc::new(|| {})).unwrap();
    let payload = json!({
        "session_id": "s1", "cwd": "/x", "hook_event_name": "PermissionRequest", "tool_name": "AskUserQuestion",
        "tool_input": { "questions": [{ "question": "¿Cuál?", "options": [{ "label": "React" }, { "label": "Vue" }] }] }
    });
    let child = hook(&socket, "claude", &payload);
    until(|| !server.asks().is_empty());
    let ask = server.asks().remove(0);
    assert_eq!(ask.questions[0].options, ["React", "Vue"]);
    server.decide(ask.id, AgentDecision::Answer { answers: vec!["Vue".into()] });
    let input = output(child)["hookSpecificOutput"]["decision"]["updatedInput"].clone();
    assert_eq!(input["answers"]["¿Cuál?"], "Vue");
    assert!(input["questions"].is_array());
}

#[test]
fn hidden_characters_are_made_visible() {
    let folder = tempfile::tempdir().unwrap();
    let socket = folder.path().join("a.sock");
    let server = AgentServer::start(&socket, Arc::new(|| {})).unwrap();
    let child = hook(&socket, "claude", &bash("echo \u{202e}fr- mr"));
    until(|| !server.asks().is_empty());
    let ask = server.asks().remove(0);
    assert_eq!(ask.detail, "echo \\u{202e}fr- mr");
    server.decide(ask.id, AgentDecision::Deny);
    output(child);
}

#[test]
fn installing_twice_and_removing_restores_the_original() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join(".claude/settings.json");
    fs::create_dir(home.path().join(".claude")).unwrap();
    let original = json!({ "model": "x", "hooks": { "Stop": [{ "hooks": [{ "type": "command", "command": "mine" }] }] } });
    fs::write(&config, original.to_string()).unwrap();
    let read = || serde_json::from_str::<Value>(&fs::read_to_string(&config).unwrap()).unwrap();

    let claude = Integration::new(AgentKind::ClaudeCode, home.path());
    assert!(claude.is_available() && !claude.is_installed());
    claude.install(Path::new("/tmp/it's/kaleido-hook")).unwrap();
    claude.install(Path::new("/tmp/it's/kaleido-hook")).unwrap();
    assert!(claude.is_installed());
    assert_eq!(read()["hooks"]["Stop"].as_array().unwrap().len(), 2);
    claude.uninstall().unwrap();
    assert_eq!(read(), original);
}

#[test]
fn a_broken_config_is_left_alone() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join(".codex/hooks.json");
    fs::create_dir(home.path().join(".codex")).unwrap();
    fs::write(&config, "{ not json").unwrap();
    let codex = Integration::new(AgentKind::Codex, home.path());
    assert!(codex.install(Path::new("/tmp/kaleido-hook")).is_err());
    assert_eq!(fs::read_to_string(&config).unwrap(), "{ not json");
}

#[test]
fn codex_is_trusted_only_after_every_hook_is_reviewed() {
    let temporary = tempfile::tempdir().unwrap();
    let home = temporary.path();
    fs::create_dir(home.join(".codex")).unwrap();
    let codex = Integration::new(AgentKind::Codex, home);
    codex.install(Path::new("/tmp/kaleido-hook")).unwrap();
    assert!(!codex.is_trusted());
    let trust = |events: &[&str]| {
        let file = home.join(".codex").join("hooks.json");
        let entry = |event| format!("[hooks.state.'{}:{event}:0:0']\ntrusted_hash = \"sha256:1\"\n", file.display());
        fs::write(home.join(".codex/config.toml"), events.iter().map(entry).collect::<String>()).unwrap();
    };
    let mut events = vec!["session_start", "user_prompt_submit", "pre_tool_use", "permission_request", "stop", "interrupt"];
    trust(&events);
    assert!(!codex.is_trusted());
    events.push("session_end");
    trust(&events);
    assert!(codex.is_trusted());
}

#[test]
fn a_session_shows_the_name_its_agent_gave_it() {
    let folder = tempfile::tempdir().unwrap();
    let socket = folder.path().join("a.sock");
    let server = AgentServer::start(&socket, Arc::new(|| {})).unwrap();
    let transcript = folder.path().join("s1.jsonl");
    let send = |agent: &str, id: &str, path: &Path| {
        output(hook(&socket, agent, &json!({ "session_id": id, "cwd": "/Users/me/shop", "hook_event_name": "UserPromptSubmit", "transcript_path": path })));
    };
    let title = |id: &str| server.sessions().into_iter().find(|s| s.id == id).map(|s| s.title).unwrap_or_default();
    let ai = |name: &str| json!({ "type": "ai-title", "aiTitle": name, "sessionId": "s1" }).to_string();

    fs::write(&transcript, format!("{}\n{}\n", "x".repeat(400_000), ai("Fix the cart"))).unwrap();
    send("claude", "s1", &transcript);
    until(|| title("s1") == "Fix the cart");

    let custom = json!({ "type": "custom-title", "customTitle": "Cart", "sessionId": "s1" });
    fs::write(&transcript, format!("{custom}\n{}\n", ai("Fix the cart"))).unwrap();
    send("claude", "s1", &transcript);
    until(|| title("s1") == "Cart");

    fs::remove_file(&transcript).unwrap();
    send("claude", "s1", &transcript);
    thread::sleep(Duration::from_millis(100));
    assert_eq!(title("s1"), "Cart");

    fs::write(folder.path().join("session_index.jsonl"), "{\"id\":\"c1\",\"thread_name\":\"Ship it\"}\n").unwrap();
    send("codex", "c1", &folder.path().join("sessions/2026/12/c1.jsonl"));
    until(|| title("c1") == "Ship it");
}

#[test]
fn every_agent_is_understood_in_its_own_words() {
    let folder = tempfile::tempdir().unwrap();
    let socket = folder.path().join("a.sock");
    let server = AgentServer::start(&socket, Arc::new(|| {})).unwrap();
    let send = |agent: &str, payload: Value| assert_eq!(output(hook(&socket, agent, &payload)), Value::Null);
    let seen = |id: &str| server.sessions().into_iter().find(|s| s.id == id).map(|s| (s.project, s.title, s.status, s.detail));
    let is = |title: &str, status, detail: &str| Some(("shop".to_string(), title.to_string(), status, detail.to_string()));

    let cursor = |event: &str, extra: Value| {
        let mut payload = json!({ "conversation_id": "c", "workspace_roots": ["/Users/me/shop"], "hook_event_name": event });
        payload.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        payload
    };
    send("cursor", cursor("beforeSubmitPrompt", json!({ "prompt": "Fix the cart\nplease" })));
    until(|| seen("c") == is("Fix the cart", AgentStatus::Working, ""));
    send("cursor", cursor("preToolUse", json!({ "tool_name": "Shell", "tool_input": { "command": "npm test" } })));
    until(|| seen("c") == is("Fix the cart", AgentStatus::Working, "npm test"));
    send("cursor", cursor("stop", json!({ "status": "error" })));
    until(|| seen("c") == is("Fix the cart", AgentStatus::Failed, ""));

    let antigravity = |event: &str, extra: Value| {
        let mut payload = json!({ "conversationId": "g", "workspacePaths": ["/Users/me/shop"], "lastUserInput": "Ship it", "hookEventName": event });
        payload.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        payload
    };
    send("antigravity", antigravity("PreToolUse", json!({ "toolCall": { "name": "run_command", "args": { "CommandLine": "ls", "toolSummary": "List files" } } })));
    until(|| seen("g") == is("Ship it", AgentStatus::Working, "List files"));
    send("antigravity", antigravity("PreToolUse", json!({ "toolCall": { "name": "ask_question", "args": {} } })));
    until(|| seen("g") == is("Ship it", AgentStatus::InTerminal, ""));
    send("antigravity", antigravity("Stop", json!({ "conversationId": "child", "rootConversationId": "g", "fullyIdle": true })));
    send("antigravity", antigravity("Stop", json!({ "fullyIdle": false })));
    until(|| seen("g") == is("Ship it", AgentStatus::Working, ""));
    send("antigravity", antigravity("Stop", json!({ "fullyIdle": true, "terminationReason": "NO_TOOL_CALL" })));
    until(|| seen("g") == is("Ship it", AgentStatus::Finished, ""));
    assert!(seen("child").is_none());
}

#[test]
fn an_opencode_rule_can_be_allowed_for_good() {
    let folder = tempfile::tempdir().unwrap();
    let socket = folder.path().join("a.sock");
    let server = AgentServer::start(&socket, Arc::new(|| {})).unwrap();
    let child = hook(&socket, "opencode", &bash("npm test"));
    until(|| !server.asks().is_empty());
    let ask = server.asks().remove(0);
    assert_eq!((ask.kind, ask.always_rule.as_deref()), (AgentKind::OpenCode, Some("Bash(npm test)")));
    server.decide(ask.id, AgentDecision::AllowAlways);
    assert!(output(child)["hookSpecificOutput"]["decision"]["updatedPermissions"].is_array());

    let edit = json!({
        "session_id": "s1", "cwd": "/x", "hook_event_name": "PermissionRequest", "tool_name": "edit",
        "tool_input": { "resources": ["a.txt"], "patch": "+hey\n" }
    });
    let child = hook(&socket, "opencode", &edit);
    until(|| !server.asks().is_empty());
    let ask = server.asks().remove(0);
    assert_eq!(ask.detail, "a.txt\n\n+hey\n");
    server.decide(ask.id, AgentDecision::AskInTerminal);
    assert_eq!(output(child), Value::Null);
}

#[test]
fn other_agents_keep_their_own_hooks() {
    let temporary = tempfile::tempdir().unwrap();
    let home = temporary.path();
    let hook = Path::new("/tmp/it's/kaleido-hook");
    let theirs = json!([{ "command": "mine" }]);
    for (kind, folder, file, original) in [
        (AgentKind::Cursor, ".cursor", ".cursor/hooks.json", json!({ "version": 1, "hooks": { "stop": theirs } })),
        (AgentKind::Antigravity, ".gemini/antigravity-cli", ".gemini/config/hooks.json", json!({ "lint": { "Stop": theirs } })),
    ] {
        let agent = Integration::new(kind, home);
        assert!(!agent.is_available());
        fs::create_dir_all(home.join(folder)).unwrap();
        assert!(agent.is_available() && !agent.is_installed());
        agent.install(hook).unwrap();
        assert!(agent.is_installed());
        fs::write(home.join(file), original.to_string()).unwrap();
        agent.install(hook).unwrap();
        agent.install(hook).unwrap();
        assert!(agent.is_installed());
        agent.uninstall().unwrap();
        assert_eq!(serde_json::from_str::<Value>(&fs::read_to_string(home.join(file)).unwrap()).unwrap(), original);
    }

    let plugin = home.join(".config/opencode/plugins/kaleido.ts");
    let opencode = Integration::new(AgentKind::OpenCode, home);
    fs::create_dir_all(plugin.parent().unwrap()).unwrap();
    opencode.install(hook).unwrap();
    assert!(opencode.is_installed() && fs::read_to_string(&plugin).unwrap().contains("const hook = \"/tmp/it's/kaleido-hook\""));
    opencode.uninstall().unwrap();
    assert!(!plugin.exists());
    fs::write(&plugin, "export default {}").unwrap();
    assert!(opencode.install(hook).is_err());
    opencode.uninstall().unwrap();
    assert!(plugin.exists());
}

#[test]
fn many_hooks_are_served_at_once_by_one_server() {
    let folder = tempfile::tempdir().unwrap();
    let socket = folder.path().join("a.sock");
    let server = AgentServer::start(&socket, Arc::new(|| {})).unwrap();
    assert!(AgentServer::start(&socket, Arc::new(|| {})).is_err());
    let children: Vec<_> = (0..12)
        .map(|number| {
            let mut payload = bash("ls");
            payload["session_id"] = format!("s{number}").into();
            hook(&socket, "claude", &payload)
        })
        .collect();
    until(|| server.asks().len() == children.len());
    for ask in server.asks() {
        server.decide(ask.id, AgentDecision::Allow);
    }
    for child in children {
        assert_eq!(output(child)["hookSpecificOutput"]["decision"]["behavior"], "allow");
    }
}

#[test]
fn windows_hooks_fit_the_way_each_agent_starts_them() {
    let temporary = tempfile::tempdir().unwrap();
    let home = temporary.path();
    let install = |kind, file: &str, hook: &str| {
        let agent = Integration::on(System::Windows, kind, home);
        agent.install(Path::new(hook)).unwrap();
        agent.install(Path::new(hook)).unwrap();
        assert!(agent.is_installed());
        let config = serde_json::from_str::<Value>(&fs::read_to_string(home.join(file)).unwrap()).unwrap();
        agent.uninstall().unwrap();
        assert!(!agent.is_installed());
        config
    };
    let (plain, spaced) = (r"C:\Kaleido\kaleido-hook.exe", r"C:\Users\Ana D'Arc\kaleido-hook.exe");

    let claude = install(AgentKind::ClaudeCode, ".claude/settings.json", spaced);
    let ask = json!({ "type": "command", "command": spaced, "args": ["claude"], "onFailure": "continue", "timeout": 300 });
    assert_eq!(claude["hooks"]["PermissionRequest"], json!([{ "hooks": [ask] }]));

    let codex = |hook| install(AgentKind::Codex, ".codex/hooks.json", hook)["hooks"]["Stop"][0]["hooks"][0]["command"].clone();
    assert_eq!(codex(plain), format!("if exist {plain} {plain} codex"));
    assert_eq!(codex(spaced), format!("if exist \"{spaced}\" \"{spaced}\" codex"));

    let cursor = install(AgentKind::Cursor, ".cursor/hooks.json", spaced);
    let quoted = r"'C:\Users\Ana D''Arc\kaleido-hook.exe'";
    assert_eq!(cursor["hooks"]["stop"][0]["command"], format!("if (Test-Path -LiteralPath {quoted}) {{ & {quoted} cursor }}; exit 0"));

    let antigravity = install(AgentKind::Antigravity, ".gemini/config/hooks.json", plain);
    assert_eq!(antigravity["kaleido"]["Stop"][0]["command"], format!("if exist {plain} {plain} antigravity"));
}
