//! A connection with something outside that comes and goes. Decides when to try again and which answers are late.
use jiff::Timestamp;

/// State of a connection.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LinkState {
    /// Not connected.
    #[default]
    Off,
    /// Waiting for the other side.
    Connecting,
    /// Following it.
    On,
    /// It needs the user before trying again.
    Failed,
}

/// Keeps one connection. Every attempt has a number, and news from an older one is ignored.
#[derive(Debug)]
pub struct Link {
    state: LinkState,
    attempt: u64,
    next_try: Option<Timestamp>,
    pause: i64,
}

impl Link {
    /// Waits `pause` seconds between attempts.
    pub fn new(pause: u32) -> Self {
        Self { state: LinkState::Off, attempt: 0, next_try: None, pause: i64::from(pause) }
    }

    /// State of the connection.
    pub fn state(&self) -> LinkState {
        self.state
    }

    /// Whether to connect without being asked.
    pub fn is_due(&self, now: Timestamp) -> bool {
        self.state == LinkState::Off && self.next_try.is_none_or(|at| at <= now)
    }

    /// Starts an attempt and returns its number; none while there is one.
    pub fn begin(&mut self, now: Timestamp) -> Option<u64> {
        if matches!(self.state, LinkState::Connecting | LinkState::On) {
            return None;
        }
        self.rest(now);
        self.attempt += 1;
        self.state = LinkState::Connecting;
        Some(self.attempt)
    }

    /// Whether news from this attempt still matters.
    pub fn takes(&self, attempt: u64) -> bool {
        attempt == self.attempt
    }

    /// The other side answered. False when it came too late.
    pub fn opened(&mut self, attempt: u64) -> bool {
        self.ended(attempt, LinkState::On)
    }

    /// It could not connect. An expected failure, such as a closed app, is tried again in silence. False when it came too late.
    pub fn failed(&mut self, attempt: u64, is_expected: bool) -> bool {
        self.ended(attempt, if is_expected { LinkState::Off } else { LinkState::Failed })
    }

    /// It cannot even be tried until the user does something.
    pub fn refuse(&mut self) {
        self.attempt += 1;
        self.state = LinkState::Failed;
    }

    /// The other side hung up, maybe before `opened`. False when it came too late.
    pub fn closed(&mut self, attempt: u64, now: Timestamp) -> bool {
        let is_current = self.ended(attempt, LinkState::Off);
        if is_current {
            self.attempt += 1;
            self.rest(now);
        }
        is_current
    }

    /// The user left. Whatever was on its way is ignored.
    pub fn leave(&mut self) {
        self.attempt += 1;
        self.state = LinkState::Off;
        self.next_try = None;
    }

    /// The user wants another try now.
    pub fn retry(&mut self) {
        if self.state == LinkState::Failed {
            self.state = LinkState::Off;
        }
        self.next_try = None;
    }

    fn ended(&mut self, attempt: u64, state: LinkState) -> bool {
        let is_current = self.takes(attempt);
        if is_current {
            self.state = state;
        }
        is_current
    }

    fn rest(&mut self, now: Timestamp) {
        self.next_try = Timestamp::from_second(now.as_second() + self.pause).ok();
    }
}
