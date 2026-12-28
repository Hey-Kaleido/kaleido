use jiff::Timestamp;

/// Why the computer is being kept awake.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AwakeReason {
    /// The user asked for it.
    Manual {
        /// End of the session; none means until turned off.
        until: Option<Timestamp>,
    },
    /// A chosen app is running.
    App {
        /// Display name of the app.
        name: String,
    },
    /// It is working time.
    WorkHours,
    /// A coding agent is working.
    Agents,
}

/// Result of evaluating every awake rule.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AwakeState {
    /// All rules that apply now; empty lets the computer sleep.
    pub reasons: Vec<AwakeReason>,
    /// Whether chat presence is being kept.
    pub presence_active: bool,
}

impl AwakeState {
    /// True when at least one rule applies.
    pub fn is_awake(&self) -> bool {
        !self.reasons.is_empty()
    }
}
