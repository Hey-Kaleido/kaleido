use jiff::Timestamp;

/// A single countdown.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TimerState {
    /// No countdown.
    #[default]
    Off,
    /// Counting down.
    Running {
        /// When it reaches zero.
        ends_at: Timestamp,
        /// Full length.
        total_seconds: u32,
    },
    /// Stopped with time left.
    Paused {
        /// Time left.
        left_seconds: u32,
        /// Full length.
        total_seconds: u32,
    },
}

impl TimerState {
    /// Starts a countdown between one minute and one day.
    pub fn start(minutes: u32, now: Timestamp) -> Self {
        let total_seconds = minutes.clamp(1, 24 * 60) * 60;
        Self::Running { ends_at: after(now, total_seconds), total_seconds }
    }

    /// Freezes a running countdown; otherwise does nothing.
    pub fn pause(self, now: Timestamp) -> Self {
        match self {
            Self::Running { ends_at, total_seconds } => {
                let left = (ends_at.as_second() - now.as_second()).max(0) as u32;
                Self::Paused { left_seconds: left, total_seconds }
            }
            other => other,
        }
    }

    /// Continues a paused countdown; otherwise does nothing.
    pub fn resume(self, now: Timestamp) -> Self {
        match self {
            Self::Paused { left_seconds, total_seconds } => Self::Running { ends_at: after(now, left_seconds), total_seconds },
            other => other,
        }
    }

    /// True once a running countdown reaches zero.
    pub fn is_due(self, now: Timestamp) -> bool {
        matches!(self, Self::Running { ends_at, .. } if ends_at <= now)
    }
}

fn after(now: Timestamp, seconds: u32) -> Timestamp {
    Timestamp::from_second(now.as_second() + i64::from(seconds)).unwrap_or(now)
}
