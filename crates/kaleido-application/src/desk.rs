use jiff::Timestamp;
use kaleido_domain::{AgentAsk, AgentBoard, AgentChange, AgentEvent, AgentSession, AgentStatus};

/// How a request stopped waiting here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Closing {
    /// Answered here, or its agent moved on.
    Settled,
    /// Handed over to the agent's own prompt.
    LeftToTerminal,
}

/// Tracks running agents and the requests waiting for an answer.
#[derive(Debug, Default)]
pub struct AgentDesk {
    board: AgentBoard,
    asks: Vec<AgentAsk>,
    last_id: u64,
}

impl AgentDesk {
    /// Known sessions, most urgent first.
    pub fn sessions(&self) -> Vec<AgentSession> {
        self.board.sessions()
    }

    /// Oldest first: agents are answered in the order they asked.
    pub fn asks(&self) -> Vec<AgentAsk> {
        self.asks.clone()
    }

    /// Whether any agent is working.
    pub fn is_working(&self) -> bool {
        self.board.sessions().iter().any(|s| s.status == AgentStatus::Working)
    }

    /// Applies a reported change.
    pub fn record(&mut self, event: AgentEvent, now: Timestamp) {
        // Background hooks may arrive after the request they precede.
        let is_blocked = self.asks.iter().any(|ask| ask.session_id == event.session_id);
        if is_blocked && matches!(event.change, AgentChange::Working { .. }) {
            return;
        }
        self.board.apply(event, now);
    }

    /// Queues a request, blocks its session and returns its identifier.
    pub fn open(&mut self, mut ask: AgentAsk, now: Timestamp) -> u64 {
        self.last_id += 1;
        ask.id = self.last_id;
        let detail = ask.questions.first().map_or_else(|| ask.tool.clone(), |q| q.text.clone());
        self.board.apply(event(&ask, AgentChange::NeedsYou { detail }), now);
        self.asks.push(ask);
        self.last_id
    }

    /// Takes a request off the queue and updates its session.
    pub fn close(&mut self, id: u64, closing: Closing, now: Timestamp) {
        let Some(index) = self.asks.iter().position(|ask| ask.id == id) else { return };
        let ask = self.asks.remove(index);
        if !self.asks.iter().any(|other| other.session_id == ask.session_id) {
            let detail = ask.tool.clone();
            let change = match closing {
                Closing::Settled => AgentChange::Working { detail },
                Closing::LeftToTerminal => AgentChange::LeftToTerminal { detail },
            };
            self.board.apply(event(&ask, change), now);
        }
    }

    /// Drops sessions that stopped reporting.
    pub fn forget_stale(&mut self, now: Timestamp) {
        self.board.forget_stale(now);
    }
}

fn event(ask: &AgentAsk, change: AgentChange) -> AgentEvent {
    AgentEvent { session_id: ask.session_id.clone(), kind: ask.kind, project: ask.project.clone(), title: ask.title.clone(), change }
}
