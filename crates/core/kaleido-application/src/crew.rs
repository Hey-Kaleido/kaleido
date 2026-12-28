//! What changed among the coding agents since the last look.
use kaleido_domain::{AgentAsk, AgentSession, AgentStatus};
use std::collections::{HashMap, HashSet};

/// What the island must do about the agents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrewNews {
    /// A new request arrived.
    Asked,
    /// The last request is gone.
    Cleared,
}

/// Sessions and requests as they were.
#[derive(Debug, Default)]
pub(crate) struct Crew {
    statuses: HashMap<String, AgentStatus>,
    asks: Vec<u64>,
    handed_over: HashSet<String>,
}

impl Crew {
    /// Whether an agent waits for the user.
    pub(crate) fn waits(&self) -> bool {
        !self.asks.is_empty()
    }

    /// The user sent this session back to its terminal, so its next status is not news.
    pub(crate) fn hand_over(&mut self, session: String) {
        self.handed_over.insert(session);
    }

    /// Returns the sessions whose status is news, and what happened with the requests.
    pub(crate) fn follow<'a>(&mut self, sessions: &'a [AgentSession], asks: &[AgentAsk]) -> (Vec<&'a AgentSession>, Vec<CrewNews>) {
        let changed = sessions.iter().filter(|session| self.statuses.get(&session.id).is_some_and(|before| *before != session.status));
        let changed = changed.collect::<Vec<_>>().into_iter().filter(|session| {
            let is_expected = self.handed_over.remove(&session.id) && session.status == AgentStatus::InTerminal;
            !is_expected
        });
        let changed = changed.collect();
        self.statuses = sessions.iter().map(|session| (session.id.clone(), session.status)).collect();
        let next: Vec<_> = asks.iter().map(|ask| ask.id).collect();
        let mut news = Vec::new();
        if next.iter().any(|id| !self.asks.contains(id)) {
            news.push(CrewNews::Asked);
        }
        if next.is_empty() && self.waits() {
            news.push(CrewNews::Cleared);
        }
        self.asks = next;
        (changed, news)
    }
}
