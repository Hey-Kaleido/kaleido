//! Volume of each app.

/// How loud an app should be. Zero silences it and 100 leaves it as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VolumeChange {
    /// Exactly this much.
    Set {
        /// From 0 to 100.
        percent: u8,
    },
    /// Up or down from where it is.
    Move {
        /// Points to add.
        points: i8,
    },
}

impl VolumeChange {
    /// The new volume of an app that is at `current`.
    pub fn apply(self, current: u8) -> u8 {
        match self {
            Self::Set { percent } => percent.min(100),
            Self::Move { points } => current.saturating_add_signed(points).min(100),
        }
    }
}
