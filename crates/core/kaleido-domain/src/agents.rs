use jiff::Timestamp;

const FORGET_FINISHED_SECONDS: i64 = 30 * 60;
const FORGET_SILENT_SECONDS: i64 = 3 * 60 * 60;

/// Coding agents Kaleido can listen to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AgentKind {
    /// Anthropic's Claude Code.
    ClaudeCode,
    /// OpenAI's Codex.
    Codex,
    /// Cursor, in its app and its CLI.
    Cursor,
    /// Google's Antigravity, in its app, IDE and CLI.
    Antigravity,
    /// OpenCode.
    OpenCode,
}

impl AgentKind {
    /// Every agent Kaleido can connect, in display order.
    pub const ALL: [Self; 5] = [Self::ClaudeCode, Self::Codex, Self::Cursor, Self::Antigravity, Self::OpenCode];

    /// Product name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ClaudeCode => "Claude Code",
            Self::Codex => "Codex",
            Self::Cursor => "Cursor",
            Self::Antigravity => "Antigravity",
            Self::OpenCode => "OpenCode",
        }
    }

    /// Program and arguments that open the agent in a terminal, with a question if there is one.
    /// The words are not quoted: each app quotes them for its own shell.
    pub fn launch(self, question: Option<&str>) -> Vec<String> {
        let (program, option) = match self {
            Self::ClaudeCode => ("claude", "--"),
            Self::Codex => ("codex", "--"),
            Self::Cursor => ("cursor-agent", "--"),
            Self::Antigravity => ("agy", "-i"),
            Self::OpenCode => ("opencode", "--prompt"),
        };
        let mut words = vec![program.to_owned()];
        words.extend(question.into_iter().flat_map(|question| [option.to_owned(), question.to_owned()]));
        words
    }
}

/// What a session is doing right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentStatus {
    /// Open, with nothing to do.
    Idle,
    /// Running a turn.
    Working,
    /// Blocked until someone answers.
    NeedsYou,
    /// Blocked on its own prompt, outside Kaleido.
    InTerminal,
    /// Its last turn ended normally.
    Finished,
    /// Its last turn ended with an error.
    Failed,
}

/// One running agent, as shown to the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentSession {
    /// The agent's own session identifier.
    pub id: String,
    /// Which agent runs it.
    pub kind: AgentKind,
    /// Name of the folder it works in.
    pub project: String,
    /// Name of the session; empty while the agent has not chosen one.
    pub title: String,
    /// Current status.
    pub status: AgentStatus,
    /// One line about the latest activity; may be empty.
    pub detail: String,
    /// When the agent last reported.
    pub updated_at: Timestamp,
}

impl AgentSession {
    /// What to call it: its own name, else its folder, else its agent.
    pub fn name(&self) -> &str {
        [self.title.as_str(), &self.project].into_iter().find(|name| !name.is_empty()).unwrap_or_else(|| self.kind.name())
    }
}

/// What an agent just reported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentChange {
    /// A session opened.
    Started,
    /// A turn is running.
    Working {
        /// Current step; empty while thinking.
        detail: String,
    },
    /// The agent is blocked.
    NeedsYou {
        /// What it is waiting for.
        detail: String,
    },
    /// The agent now asks in its own terminal.
    LeftToTerminal {
        /// What it is waiting for.
        detail: String,
    },
    /// A turn ended.
    Finished {
        /// First line of the agent's reply; may be empty.
        detail: String,
    },
    /// A turn ended with an error.
    Failed,
    /// The session closed.
    Ended,
}

/// A change in one session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentEvent {
    /// Session that changed.
    pub session_id: String,
    /// Agent that runs it.
    pub kind: AgentKind,
    /// Name of the folder it works in.
    pub project: String,
    /// Name of the session; empty while the agent has not chosen one.
    pub title: String,
    /// What happened.
    pub change: AgentChange,
}

/// A multiple-choice question from an agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentQuestion {
    /// The question itself.
    pub text: String,
    /// Labels to choose from.
    pub options: Vec<String>,
    /// Whether several options may be chosen.
    pub allows_many: bool,
}

/// An agent is blocked until someone answers this.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentAsk {
    /// Unique while the app runs.
    pub id: u64,
    /// Session that is blocked.
    pub session_id: String,
    /// Agent that asks.
    pub kind: AgentKind,
    /// Name of the folder it works in.
    pub project: String,
    /// Name of the session; empty while the agent has not chosen one.
    pub title: String,
    /// Tool the agent wants to use.
    pub tool: String,
    /// Everything the approval covers, never shortened.
    pub detail: String,
    /// The rule an "always allow" would add, when the agent offers one.
    pub always_rule: Option<String>,
    /// Questions to answer; empty for a plain permission.
    pub questions: Vec<AgentQuestion>,
}

impl AgentAsk {
    /// Where the request comes from: the session's name and its folder.
    pub fn origin(&self) -> String {
        [self.title.as_str(), &self.project].into_iter().filter(|name| !name.is_empty()).collect::<Vec<_>>().join(" · ")
    }
}

/// The user's answer to an [`AgentAsk`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentDecision {
    /// Approve this one time.
    Allow,
    /// Approve and add the offered rule.
    AllowAlways,
    /// Reject it.
    Deny,
    /// One answer per question, in order.
    Answer {
        /// Chosen labels, joined by commas when several apply.
        answers: Vec<String>,
    },
    /// Let the agent's own prompt handle it.
    AskInTerminal,
}

/// Every known session.
#[derive(Debug, Default)]
pub struct AgentBoard {
    sessions: Vec<AgentSession>,
}

impl AgentBoard {
    /// Most urgent first, then most recent.
    pub fn sessions(&self) -> Vec<AgentSession> {
        let rank = |status| match status {
            AgentStatus::NeedsYou => 0,
            AgentStatus::InTerminal => 1,
            AgentStatus::Working => 2,
            AgentStatus::Finished | AgentStatus::Failed => 3,
            AgentStatus::Idle => 4,
        };
        let mut sessions = self.sessions.clone();
        sessions.sort_by_key(|s| (rank(s.status), -s.updated_at.as_second()));
        sessions
    }

    /// Folds an event into its session.
    pub fn apply(&mut self, event: AgentEvent, now: Timestamp) {
        if event.change == AgentChange::Ended {
            self.sessions.retain(|s| s.id != event.session_id);
            return;
        }
        let (status, detail) = match event.change {
            AgentChange::Working { detail } => (AgentStatus::Working, detail),
            AgentChange::NeedsYou { detail } => (AgentStatus::NeedsYou, detail),
            AgentChange::LeftToTerminal { detail } => (AgentStatus::InTerminal, detail),
            AgentChange::Finished { detail } => (AgentStatus::Finished, detail),
            AgentChange::Failed => (AgentStatus::Failed, String::new()),
            AgentChange::Started | AgentChange::Ended => (AgentStatus::Idle, String::new()),
        };
        let next = AgentSession { id: event.session_id, kind: event.kind, project: event.project, title: event.title, status, detail, updated_at: now };
        match self.sessions.iter_mut().find(|s| s.id == next.id) {
            Some(session) => {
                let title = if next.title.is_empty() { std::mem::take(&mut session.title) } else { next.title };
                *session = AgentSession { title, ..next };
            }
            None => self.sessions.push(next),
        }
    }

    /// Agents that crash never say goodbye.
    pub fn forget_stale(&mut self, now: Timestamp) {
        self.sessions.retain(|s| {
            let age = now.as_second() - s.updated_at.as_second();
            match s.status {
                AgentStatus::NeedsYou => true,
                AgentStatus::Working => age < FORGET_SILENT_SECONDS,
                // A terminal answer is not reported, so this status is only a hint.
                AgentStatus::InTerminal | AgentStatus::Finished | AgentStatus::Failed | AgentStatus::Idle => age < FORGET_FINISHED_SECONDS,
            }
        });
    }
}
