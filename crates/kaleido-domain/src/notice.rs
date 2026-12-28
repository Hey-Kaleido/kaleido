use jiff::Timestamp;

const KEEP_SECONDS: i64 = 24 * 60 * 60;
const MOST: usize = 20;

/// What happened while the user may have been looking elsewhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    /// A countdown reached zero.
    TimerFinished,
    /// An agent ended its turn.
    AgentFinished,
    /// An agent stopped with an error.
    AgentFailed,
    /// A request went unanswered here and now waits in the agent's terminal.
    AgentWaitsInTerminal,
}

/// News that stays until the user dismisses it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// Unique while the app runs.
    pub id: u64,
    /// What happened.
    pub kind: NoticeKind,
    /// Who it is about; a newer notice from the same source replaces the older one.
    pub source: String,
    /// Name to show; may be empty.
    pub subject: String,
    /// One more line; may be empty.
    pub detail: String,
    /// When it happened.
    pub at: Timestamp,
    /// Whether the user has opened the island since.
    pub is_seen: bool,
}

/// Notices the user has not dismissed, newest first.
#[derive(Debug, Default)]
pub struct Inbox {
    notices: Vec<Notice>,
    last_id: u64,
}

impl Inbox {
    /// Adds a notice; its identifier and seen mark are set here.
    pub fn post(&mut self, notice: Notice) {
        self.last_id += 1;
        self.notices.retain(|old| old.source != notice.source);
        self.notices.insert(0, Notice { id: self.last_id, is_seen: false, ..notice });
        self.notices.truncate(MOST);
    }

    /// Everything from the last day that is still pending.
    pub fn notices(&self, now: Timestamp) -> Vec<Notice> {
        self.notices.iter().filter(|notice| now.as_second() - notice.at.as_second() < KEEP_SECONDS).cloned().collect()
    }

    /// Marks everything as seen without removing it.
    pub fn mark_seen(&mut self) {
        self.notices.iter_mut().for_each(|notice| notice.is_seen = true);
    }

    /// Marks what one source left as seen: the user is already back with it.
    pub fn see(&mut self, source: &str) {
        self.notices.iter_mut().filter(|notice| notice.source == source).for_each(|notice| notice.is_seen = true);
    }

    /// Removes one notice.
    pub fn dismiss(&mut self, id: u64) {
        self.notices.retain(|notice| notice.id != id);
    }

    /// Removes a "waits in the terminal" notice once its agent moves on.
    pub fn resolve(&mut self, source: &str) {
        self.notices.retain(|notice| notice.source != source || notice.kind != NoticeKind::AgentWaitsInTerminal);
    }

    /// Removes everything.
    pub fn clear(&mut self) {
        self.notices.clear();
    }
}
