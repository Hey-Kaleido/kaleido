//! Adds and removes Kaleido's hooks without touching anyone else's.
use serde_json::{Map, Value, json};
use std::{fs, io::{self, Write}, path::{Path, PathBuf}};
use kaleido_domain::AgentKind;

const MARKER: &str = "kaleido-hook";
/// Antigravity groups hooks under a name of our choice.
const GROUP: &str = "kaleido";
const PLUGIN: &str = include_str!("opencode.ts");

/// Why an agent's configuration was not changed.
#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    /// The file could not be read or written.
    #[error("{0}: {1}")]
    Io(PathBuf, io::Error),
    /// The file is not JSON.
    #[error("{0} is not valid JSON, so it was left untouched")]
    InvalidConfig(PathBuf),
}

/// The system whose shells will run the hooks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum System {
    /// macOS and Linux: every agent uses a POSIX shell.
    Unix,
    /// Windows: every agent starts commands in its own way.
    Windows,
}

/// Kaleido's hooks inside one agent's user configuration.
pub struct Integration {
    kind: AgentKind,
    system: System,
    folder: PathBuf,
    config: PathBuf,
}

impl Integration {
    /// Locates the agent's configuration under `home`, for the system this was built for.
    pub fn new(kind: AgentKind, home: &Path) -> Self {
        Self::on(if cfg!(windows) { System::Windows } else { System::Unix }, kind, home)
    }

    /// Locates the agent's configuration under `home` and writes commands for `system`.
    pub fn on(system: System, kind: AgentKind, home: &Path) -> Self {
        let (folder, file) = match kind {
            AgentKind::ClaudeCode => (home.join(".claude"), "settings.json"),
            AgentKind::Codex => (home.join(".codex"), "hooks.json"),
            AgentKind::Cursor => (home.join(".cursor"), "hooks.json"),
            AgentKind::Antigravity => (home.join(".gemini"), "config/hooks.json"),
            AgentKind::OpenCode => (home.join(".config/opencode"), "plugins/kaleido.ts"),
        };
        Self { kind, system, config: folder.join(file), folder }
    }

    /// The agent has run on this computer at least once.
    pub fn is_available(&self) -> bool {
        match self.kind {
            // Gemini CLI shares the parent folder.
            AgentKind::Antigravity => ["antigravity", "antigravity-cli", "antigravity-ide"].iter().any(|name| self.folder.join(name).is_dir()),
            _ => self.folder.is_dir(),
        }
    }

    /// Whether Kaleido's hooks are present.
    pub fn is_installed(&self) -> bool {
        if self.kind == AgentKind::OpenCode {
            return self.owns_plugin();
        }
        self.read().is_ok_and(|config| {
            if self.kind == AgentKind::Antigravity {
                return config[GROUP].is_object();
            }
            let events = config["hooks"].as_object();
            events.is_some_and(|events| events.values().filter_map(Value::as_array).flatten().any(is_ours))
        })
    }

    /// Whether the agent will run the hooks. Codex skips them until the user reviews them with `/hooks`.
    pub fn is_trusted(&self) -> bool {
        if self.kind != AgentKind::Codex {
            return true;
        }
        let Ok(config) = self.read() else { return false };
        let state = fs::read_to_string(self.folder.join("config.toml")).ok().and_then(|text| text.parse::<toml::Table>().ok());
        let Some(state) = state.as_ref().and_then(|table| table.get("hooks")?.get("state")?.as_table()) else { return false };
        let file = self.config.to_string_lossy();
        let mut ours = config["hooks"].as_object().into_iter().flatten().flat_map(|(event, groups)| {
            let groups = groups.as_array().into_iter().flatten().enumerate();
            groups.filter(|(_, group)| is_ours(group)).map(|(index, _)| format!("{file}:{}:{index}:0", snake_case(event)))
        }).peekable();
        ours.peek().is_some() && ours.all(|key| state.get(&key).is_some_and(|entry| entry.get("trusted_hash").is_some()))
    }

    /// Adds the hooks, replacing any earlier version of them.
    pub fn install(&self, hook: &Path) -> Result<(), InstallError> {
        if self.kind == AgentKind::OpenCode {
            return self.install_plugin(hook);
        }
        let mut config = self.read()?;
        remove_ours(&mut config);
        let (name, events): (_, &[&str]) = match self.kind {
            AgentKind::ClaudeCode => {
                ("claude", &["SessionStart", "UserPromptSubmit", "PreToolUse", "PermissionRequest", "Stop", "StopFailure", "SessionEnd"])
            }
            AgentKind::Codex => ("codex", &["SessionStart", "UserPromptSubmit", "PreToolUse", "PermissionRequest", "Stop", "Interrupt", "SessionEnd"]),
            AgentKind::Cursor => ("cursor", &["sessionStart", "beforeSubmitPrompt", "preToolUse", "stop", "sessionEnd"]),
            AgentKind::Antigravity | AgentKind::OpenCode => ("antigravity", &["SessionStart", "PreInvocation", "PreToolUse", "Stop"]),
        };
        let run = self.run(&hook.to_string_lossy(), name);
        let invalid = || InstallError::InvalidConfig(self.config.clone());
        let root = config.as_object_mut().ok_or_else(invalid)?;
        if self.kind == AgentKind::Cursor {
            root.entry("version").or_insert_with(|| 1.into());
        }
        let group = if self.kind == AgentKind::Antigravity { GROUP } else { "hooks" };
        let hooks = root.entry(group).or_insert_with(|| Value::Object(Map::new())).as_object_mut().ok_or_else(invalid)?;
        for event in events {
            let mut handler = run.clone();
            handler["timeout"] = if *event == "PermissionRequest" { 300 } else { 5 }.into();
            let entry = match self.kind {
                AgentKind::Cursor => handler,
                AgentKind::Antigravity if *event != "PreToolUse" => handler,
                AgentKind::Antigravity => json!({ "matcher": "*", "hooks": [handler] }),
                _ => {
                    if *event == "PreToolUse" {
                        handler["async"] = true.into();
                    }
                    json!({ "hooks": [handler] })
                }
            };
            hooks.entry(*event).or_insert_with(|| json!([])).as_array_mut().ok_or_else(invalid)?.push(entry);
        }
        self.write(&config)
    }

    /// Removes the hooks and leaves everything else as it was.
    pub fn uninstall(&self) -> Result<(), InstallError> {
        if self.kind == AgentKind::OpenCode {
            if !self.owns_plugin() {
                return Ok(());
            }
            return fs::remove_file(&self.config).map_err(|error| InstallError::Io(self.config.clone(), error));
        }
        let mut config = self.read()?;
        remove_ours(&mut config);
        self.write(&config)
    }

    /// The part of a handler that starts the hook, and does nothing once Kaleido is gone.
    fn run(&self, path: &str, name: &str) -> Value {
        let command = match (self.system, self.kind) {
            (System::Unix, _) => {
                let path = path.replace('\'', "'\\''");
                format!("[ ! -x '{path}' ] || '{path}' {name}")
            }
            // Started without a shell, so it does not depend on Git Bash.
            (System::Windows, AgentKind::ClaudeCode) => {
                return json!({ "type": "command", "command": path, "args": [name], "onFailure": "continue" });
            }
            (System::Windows, AgentKind::Cursor) => {
                let path = path.replace('\'', "''");
                format!("if (Test-Path -LiteralPath '{path}') {{ & '{path}' {name} }}; exit 0")
            }
            (System::Windows, _) => {
                // Some agents escape quotes before cmd sees them, so they appear only when needed.
                let is_plain = path.chars().all(|c| c.is_alphanumeric() || "\\/:._-".contains(c));
                let path = if is_plain { path.to_owned() } else { format!("\"{path}\"") };
                format!("if exist {path} {path} {name}")
            }
        };
        json!({ "type": "command", "command": command })
    }

    fn owns_plugin(&self) -> bool {
        fs::read_to_string(&self.config).is_ok_and(|text| text.contains(MARKER))
    }

    /// OpenCode loads a plugin file instead of reading hooks from a configuration.
    fn install_plugin(&self, hook: &Path) -> Result<(), InstallError> {
        let failed = |error| InstallError::Io(self.config.clone(), error);
        if self.config.exists() && !self.owns_plugin() {
            return Err(failed(io::ErrorKind::AlreadyExists.into()));
        }
        let path = serde_json::to_string(&hook.to_string_lossy()).map_err(|error| failed(error.into()))?;
        let staged = self.config.with_extension("kaleido-new");
        fs::create_dir_all(self.config.parent().unwrap_or(&self.folder)).map_err(failed)?;
        fs::write(&staged, PLUGIN.replace("\"__HOOK__\"", &path)).map_err(failed)?;
        fs::rename(&staged, &self.config).map_err(failed)
    }

    fn read(&self) -> Result<Value, InstallError> {
        match fs::read_to_string(&self.config) {
            Ok(text) if text.trim().is_empty() => Ok(json!({})),
            Ok(text) => serde_json::from_str(&text).map_err(|_| InstallError::InvalidConfig(self.config.clone())),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(json!({})),
            Err(error) => Err(InstallError::Io(self.config.clone(), error)),
        }
    }

    /// Keeps a backup, then swaps the file in one step, following symlinks.
    fn write(&self, config: &Value) -> Result<(), InstallError> {
        let target = fs::canonicalize(&self.config).unwrap_or_else(|_| self.config.clone());
        let failed = |error| InstallError::Io(target.clone(), error);
        let staged = target.with_extension("json.kaleido-new");
        fs::create_dir_all(target.parent().unwrap_or(&self.folder)).map_err(failed)?;
        let mut file = fs::File::create(&staged).map_err(failed)?;
        if target.exists() {
            fs::copy(&target, target.with_extension("json.kaleido-backup")).map_err(failed)?;
            file.set_permissions(fs::metadata(&target).map_err(failed)?.permissions()).map_err(failed)?;
        }
        let text = serde_json::to_string_pretty(config).map_err(|error| failed(error.into()))?;
        file.write_all(text.as_bytes()).and_then(|()| file.write_all(b"\n")).and_then(|()| file.sync_all()).map_err(failed)?;
        fs::rename(&staged, &target).map_err(failed)
    }
}

/// `PreToolUse` becomes `pre_tool_use`, the way Codex names events in its state.
fn snake_case(event: &str) -> String {
    event.char_indices().fold(String::new(), |mut name, (index, letter)| {
        if letter.is_uppercase() && index > 0 {
            name.push('_');
        }
        name.extend(letter.to_lowercase());
        name
    })
}

fn is_ours(group: &Value) -> bool {
    // Cursor lists commands directly, without groups.
    group["hooks"].as_array().into_iter().flatten().chain([group]).any(|hook| hook["command"].as_str().is_some_and(|c| c.contains(MARKER)))
}

fn remove_ours(config: &mut Value) {
    if let Some(root) = config.as_object_mut() {
        root.remove(GROUP);
    }
    let Some(hooks) = config.get_mut("hooks").and_then(Value::as_object_mut) else { return };
    let mut emptied = Vec::new();
    for (event, groups) in hooks.iter_mut() {
        let Some(groups) = groups.as_array_mut() else { continue };
        let before = groups.len();
        groups.retain(|group| !is_ours(group));
        if groups.is_empty() && before > 0 {
            emptied.push(event.clone());
        }
    }
    hooks.retain(|event, _| !emptied.contains(event));
}
