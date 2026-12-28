//! Coding agents of the user: what they do, what they ask and how they connect.
use super::{App, News, fill, list, when};
use crate::{palette, ui::{AgentState, AskOption, AskQuestion, ConnectionRow, Glyph, SessionRow}, words::Words};
use kaleido_agents::{AgentServer, Integration};
use kaleido_application::CrewNews;
use kaleido_domain::{AgentAsk, AgentDecision, AgentKind, AgentSession, AgentStatus, Page};
use slint::{Color, ComponentHandle};
use std::{collections::{HashMap, HashSet}, env, fs, io, path::PathBuf, rc::Rc, sync::Arc, time::{Duration, Instant}};

const SHOWN: usize = 5;
/// A click meant for something else must not approve anything.
const ARMING: Duration = Duration::from_millis(600);
#[cfg(windows)]
const HOOK: &str = "kaleido-hook.exe";
#[cfg(not(windows))]
const HOOK: &str = "kaleido-hook";

/// What is known about the agents.
#[derive(Default)]
pub struct Part {
    server: Option<AgentServer>,
    sessions: Vec<AgentSession>,
    asks: Vec<AgentAsk>,
    available: Vec<AgentKind>,
    connected: HashSet<AgentKind>,
    chosen: HashMap<(u64, usize), HashSet<usize>>,
    shown: Option<(u64, Instant)>,
    questions: Vec<AskQuestion>,
    needs_trust: bool,
    is_deaf: bool,
    problem: Option<String>,
}

impl Part {
    /// Whether one of them works now.
    pub fn is_working(&self) -> bool {
        self.sessions.iter().any(|session| session.status == AgentStatus::Working)
    }

    /// The ones installed here.
    pub fn available(&self) -> &[AgentKind] {
        &self.available
    }

    /// What each question has chosen; an empty text while one waits.
    fn answers(&self, ask: &AgentAsk) -> Vec<String> {
        let one = |(at, question): (usize, &kaleido_domain::AgentQuestion)| {
            let chosen = self.chosen.get(&(ask.id, at));
            let texts = question.options.iter().enumerate().filter(|(index, _)| chosen.is_some_and(|chosen| chosen.contains(index)));
            texts.map(|(_, text)| text.clone()).collect::<Vec<_>>().join(", ")
        };
        ask.questions.iter().enumerate().map(one).collect()
    }
}

impl App {
    pub(super) fn connect_agents(self: &Rc<Self>) {
        let state = self.window.global::<AgentState>();
        when!(self, state.on_decided, |app, choice| app.decide(choice));
        when!(self, state.on_picked, |app, at, index| app.pick(at as usize, index as usize));
        when!(self, state.on_connected, |app, id| app.switch_agent(id));
        when!(self, state.on_codex_reviewed, |app| { app.copy("/hooks".into()); app.launch_agent(AgentKind::Codex, None) });
        when!(self, state.on_retried, |app| app.start_agents());
    }

    fn integration(&self, kind: AgentKind) -> Integration {
        Integration::new(kind, &self.system.home)
    }

    /// Listens to the hooks. Another copy of the app may have the place.
    pub(super) fn start_agents(self: &Rc<Self>) {
        self.look_for_agents();
        self.update_hook();
        let news = self.news.clone();
        let place = env::var_os("KALEIDO_SOCKET").map(PathBuf::from).or_else(|| self.store.folder().map(|folder| folder.join("agents.sock")));
        let server = place.and_then(|place| {
            place.parent().map(fs::create_dir_all);
            AgentServer::start(&place, Arc::new(move || { let _ = news.send(News::Agents); })).ok()
        });
        let mut part = self.agents.borrow_mut();
        part.is_deaf = server.is_none();
        part.server = server;
        drop(part);
        self.refresh();
    }

    fn look_for_agents(&self) {
        let mut part = self.agents.borrow_mut();
        part.available = AgentKind::ALL.into_iter().filter(|kind| self.integration(*kind).is_available()).collect();
        part.connected = AgentKind::ALL.into_iter().filter(|kind| self.integration(*kind).is_installed()).collect();
        part.needs_trust = part.connected.contains(&AgentKind::Codex) && !self.integration(AgentKind::Codex).is_trusted();
    }

    /// Copies the hook that came with the app to a place that survives moving it.
    fn install_hook(&self) -> io::Result<PathBuf> {
        let folder = self.store.folder().ok_or(io::ErrorKind::NotFound)?.join("bin");
        let source = env::current_exe()?.with_file_name(HOOK);
        let (staged, target) = (folder.join(format!("{HOOK}.new")), folder.join(HOOK));
        fs::create_dir_all(&folder)?;
        fs::copy(source, &staged)?;
        fs::rename(staged, &target)?;
        Ok(target)
    }

    fn update_hook(&self) {
        if self.agents.borrow().connected.is_empty() || env::var_os("KALEIDO_SOCKET").is_some() {
            return;
        }
        if let Err(error) = self.install_hook() {
            self.agents.borrow_mut().problem = Some(error.to_string());
        }
    }

    fn switch_agent(self: &Rc<Self>, id: i32) {
        let Some(kind) = kind(id) else { return };
        let is_on = self.agents.borrow().connected.contains(&kind);
        let integration = self.integration(kind);
        let result = if is_on {
            integration.uninstall().map_err(|error| error.to_string())
        } else {
            self.install_hook().map_err(|error| error.to_string()).and_then(|hook| integration.install(&hook).map_err(|error| error.to_string()))
        };
        let problem = result.err().map(|error: String| self.words().fill("Nothing was changed. %@", &[&error]));
        self.agents.borrow_mut().problem = problem;
        self.look_for_agents();
        self.refresh();
    }

    /// Opens an agent in the terminal of the user. The question is one word, never code.
    pub(super) fn launch_agent(self: &Rc<Self>, kind: AgentKind, question: Option<String>) {
        let machine = self.system.machine.clone();
        self.aside(move || machine.open_terminal(&kind.launch(question.as_deref())), |app, result| {
            let problem = result.err().map(|refusal| app.explain(&refusal));
            app.agents.borrow_mut().problem = problem;
            app.refresh();
        });
    }

    pub(super) fn has_ask(&self) -> bool {
        !self.agents.borrow().asks.is_empty()
    }

    pub(super) fn follow_agents(self: &Rc<Self>) {
        let (sessions, asks) = {
            let mut part = self.agents.borrow_mut();
            if part.needs_trust {
                part.needs_trust = !self.integration(AgentKind::Codex).is_trusted();
            }
            let Some(server) = &part.server else { return };
            (server.sessions(), server.asks())
        };
        self.meet_agents(sessions, asks);
    }

    /// Shows what the agents do now.
    pub fn meet_agents(self: &Rc<Self>, sessions: Vec<AgentSession>, asks: Vec<AgentAsk>) {
        let news = self.engine.borrow_mut().follow_agents(&sessions, &asks);
        {
            let mut part = self.agents.borrow_mut();
            part.chosen.retain(|(id, _), _| asks.iter().any(|ask| ask.id == *id));
            (part.sessions, part.asks) = (sessions, asks);
        }
        if news.contains(&CrewNews::Asked) {
            // Nobody can see the island before the welcome ends, so the terminal must ask.
            if self.is_present() {
                self.announce();
                self.ask_attention(Page::Agents);
            } else {
                let part = self.agents.borrow();
                part.asks.iter().for_each(|ask| if let Some(server) = &part.server { server.decide(ask.id, AgentDecision::AskInTerminal) });
            }
        }
        if news.contains(&CrewNews::Cleared) {
            self.relax();
        }
    }

    fn is_armed(&self) -> bool {
        self.agents.borrow().shown.is_some_and(|(_, since)| since.elapsed() >= ARMING)
    }

    fn decide(self: &Rc<Self>, choice: i32) {
        let Some(ask) = self.agents.borrow().asks.first().cloned().filter(|_| self.is_armed()) else { return };
        let answers = self.agents.borrow().answers(&ask);
        let decision = match choice {
            0 => AgentDecision::Deny,
            1 => AgentDecision::Allow,
            2 => AgentDecision::AllowAlways,
            4 if !answers.contains(&String::new()) => AgentDecision::Answer { answers },
            4 => return,
            _ => AgentDecision::AskInTerminal,
        };
        if decision == AgentDecision::AskInTerminal {
            self.engine.borrow_mut().hand_over_agent(ask.session_id.clone());
        }
        if let Some(server) = &self.agents.borrow().server {
            server.decide(ask.id, decision);
        }
        self.follow_agents();
        self.refresh();
    }

    fn pick(self: &Rc<Self>, at: usize, index: usize) {
        if !self.is_armed() {
            return;
        }
        let mut part = self.agents.borrow_mut();
        let Some((id, allows_many)) = part.asks.first().and_then(|ask| Some((ask.id, ask.questions.get(at)?.allows_many))) else { return };
        let chosen = part.chosen.entry((id, at)).or_default();
        if !allows_many {
            *chosen = HashSet::from([index]);
        } else if !chosen.remove(&index) {
            chosen.insert(index);
        }
        drop(part);
        self.refresh();
    }

    pub(super) fn show_agents(self: &Rc<Self>) {
        self.arm();
        let words = self.words();
        self.write_agents(&self.window.global::<AgentState>(), &words);
        if let Some(window) = &*self.settings.borrow() {
            self.write_agents(&window.global::<AgentState>(), &words);
        }
        if let Some(window) = &*self.welcome.borrow() {
            self.write_agents(&window.global::<AgentState>(), &words);
        }
    }

    /// A new request starts with its buttons off.
    fn arm(self: &Rc<Self>) {
        let first = self.agents.borrow().asks.first().map(|ask| ask.id);
        let shown = self.agents.borrow().shown.map(|(id, _)| id);
        if first != shown {
            self.agents.borrow_mut().shown = first.map(|id| (id, Instant::now()));
            let weak = Rc::downgrade(self);
            slint::Timer::single_shot(ARMING, move || { if let Some(app) = weak.upgrade() { app.refresh() } });
        }
    }

    fn write_agents(&self, state: &AgentState, words: &Words) {
        let is_armed = self.is_armed();
        let mut part = self.agents.borrow_mut();
        state.set_has_ask(!part.asks.is_empty());
        state.set_is_armed(is_armed);
        if let Some(ask) = part.asks.first().cloned() {
            let answers = part.answers(&ask);
            state.set_ask_glyph(look(ask.kind));
            state.set_ask_title(title(&ask.tool, words).into());
            state.set_ask_origin(format!("{} · {}", ask.kind.name(), ask.origin()).into());
            state.set_waiting(part.asks.len() as i32 - 1);
            state.set_ask_detail(ask.detail.as_str().into());
            state.set_ask_rule(ask.always_rule.clone().unwrap_or_default().into());
            state.set_can_answer(!answers.contains(&String::new()));
            let mut questions = Vec::new();
            for (at, question) in ask.questions.iter().enumerate() {
                let chosen = part.chosen.get(&(ask.id, at)).cloned().unwrap_or_default();
                let options = question.options.iter().enumerate().map(|(index, text)| AskOption { text: text.as_str().into(), is_on: chosen.contains(&index) }).collect();
                let known = part.questions.get(at).filter(|known| known.text == question.text.as_str()).cloned();
                // The same list is kept, so a choice does not build the question again.
                let mut row = known.unwrap_or_else(|| AskQuestion { text: question.text.as_str().into(), options: list([]) });
                if let Some(options) = super::sync(&row.options, options) {
                    row.options = options;
                }
                questions.push(row);
            }
            part.questions = questions.clone();
            fill!(state, get_questions, set_questions, questions);
        }
        fill!(state, get_sessions, set_sessions, part.sessions.iter().take(SHOWN).map(|session| session_row(session, words)).collect());
        let row = |kind: &AgentKind| ConnectionRow { id: number(*kind), glyph: look(*kind), name: kind.name().into(), note: words.say(note(*kind)).into(), is_on: part.connected.contains(kind) };
        fill!(state, get_all, set_all, part.available.iter().map(row).collect());
        fill!(state, get_offers, set_offers, part.available.iter().filter(|kind| !part.connected.contains(kind)).map(row).collect());
        state.set_trusts_codex(!part.needs_trust);
        state.set_is_deaf(part.is_deaf);
        state.set_problem(part.problem.clone().unwrap_or_default().into());
        state.set_note(if part.available.is_empty() {
            words.say("No compatible agents are installed on this computer.")
        } else if part.sessions.is_empty() && !part.connected.is_empty() {
            words.say("No agents running. The sessions you open from now on appear here.")
        } else {
            String::new()
        }.into());
    }

    /// What the notices say about the first request.
    pub(super) fn ask_line(&self) -> String {
        let part = self.agents.borrow();
        part.asks.first().map(|ask| self.words().fill("%@ needs you · %@", &[ask.kind.name(), if ask.title.is_empty() { &ask.project } else { &ask.title }])).unwrap_or_default()
    }

    /// Whether some agent is connected.
    pub(super) fn has_agents(&self) -> bool {
        !self.agents.borrow().connected.is_empty()
    }

    /// Agents for pictures: nothing is installed nor read.
    pub fn pretend_agents(&self, connected: &[AgentKind]) {
        let mut part = self.agents.borrow_mut();
        part.available = AgentKind::ALL.into();
        part.connected = connected.iter().copied().collect();
    }
}

fn title(tool: &str, words: &Words) -> String {
    words.say(match tool {
        "Bash" => "Wants to run a command",
        "Edit" | "Write" | "apply_patch" => "Wants to change a file",
        "ExitPlanMode" => "Has a plan ready",
        "AskUserQuestion" => "Has a question",
        _ => return words.fill("Wants to use %@", &[tool]),
    })
}

fn session_row(session: &AgentSession, words: &Words) -> SessionRow {
    let (badge, tint, status): (_, Color, _) = match session.status {
        AgentStatus::Idle => (Glyph::CircleDashed, palette::QUIET, "Ready"),
        AgentStatus::Working => (Glyph::Dots, palette::BLUE, "Thinking"),
        AgentStatus::NeedsYou => (Glyph::Alert, palette::EMBER, "Needs you"),
        AgentStatus::InTerminal => (Glyph::Agents, palette::EMBER, "Waits for you in the terminal"),
        AgentStatus::Finished => (Glyph::CheckCircle, palette::MINT, "Finished"),
        AgentStatus::Failed => (Glyph::Error, palette::RED, "Stopped by an error"),
    };
    let detail = if session.detail.is_empty() || session.status == AgentStatus::InTerminal { words.say(status) } else { session.detail.clone() };
    let line = if session.title.is_empty() || session.project.is_empty() { detail } else { format!("{} · {detail}", session.project) };
    SessionRow { glyph: look(session.kind), name: session.name().into(), line: line.into(), badge, tint, status: words.say(status).into(), is_working: session.status == AgentStatus::Working }
}

fn note(kind: AgentKind) -> &'static str {
    match kind {
        AgentKind::ClaudeCode => "Adds hooks to ~/.claude/settings.json and keeps a backup.",
        AgentKind::Codex => "Adds hooks to ~/.codex/hooks.json. Then run /hooks in Codex to trust them.",
        AgentKind::Cursor => "Adds hooks to ~/.cursor/hooks.json. Shows progress; Cursor still asks for approval itself.",
        AgentKind::Antigravity => "Adds hooks to ~/.gemini/config/hooks.json. Shows progress; Antigravity still asks for approval itself.",
        AgentKind::OpenCode => "Adds a plugin to ~/.config/opencode/plugins. Restart OpenCode to load it.",
    }
}

/// Picture of an agent.
pub(super) fn look(kind: AgentKind) -> Glyph {
    match kind {
        AgentKind::ClaudeCode => Glyph::Claude,
        AgentKind::Codex => Glyph::Codex,
        AgentKind::Cursor => Glyph::Cursor,
        AgentKind::Antigravity => Glyph::Antigravity,
        AgentKind::OpenCode => Glyph::Opencode,
    }
}

/// Number of an agent in the interface.
pub(super) fn number(kind: AgentKind) -> i32 {
    AgentKind::ALL.iter().position(|known| *known == kind).map_or(-1, |index| index as i32)
}

/// The agent of a number of the interface.
pub(super) fn kind(number: i32) -> Option<AgentKind> {
    AgentKind::ALL.get(usize::try_from(number).ok()?).copied()
}
