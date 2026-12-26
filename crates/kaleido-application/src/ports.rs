use jiff::ZonedDateTime;
use std::collections::HashSet;
use kaleido_domain::{BrainSettings, Journal, Prompt, Settings};

/// Tells the time in the user's time zone.
pub trait Clock {
    /// The current moment.
    fn now(&self) -> ZonedDateTime;
}

/// Prevents the computer from sleeping.
pub trait SleepGuard {
    /// Replaces any previous hold.
    fn hold(&self, keep_display_awake: bool);
    /// Lets the computer sleep again.
    fn release(&self);
}

/// Makes chat apps see the user as active.
pub trait PresenceKeeper {
    /// Whether the system allows simulated input.
    fn is_authorized(&self) -> bool;
    /// Time since the last real or simulated input.
    fn seconds_since_input(&self) -> f64;
    /// Simulates the smallest possible input.
    fn nudge(&self);
}

/// Lists open applications.
pub trait RunningApps {
    /// Identifiers comparable with `AppRule::app_id`.
    fn ids(&self) -> HashSet<String>;
}

/// Persists preferences.
pub trait SettingsStore {
    /// Saved settings, or defaults when none are readable.
    fn load(&self) -> Settings;
    /// Overwrites the saved settings.
    fn save(&self, settings: &Settings);
}

/// Persists what got done.
pub trait JournalStore {
    /// Saved journal, or an empty one when none is readable.
    fn load_journal(&self) -> Journal;
    /// Overwrites the saved journal.
    fn save_journal(&self, journal: &Journal);
}

/// Why a question was not answered. Never carries the key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrainError {
    /// No provider, model or safe address is set.
    NotReady,
    /// The key was refused.
    BadKey,
    /// The agent that should answer is not installed.
    NoAgent,
    /// The agent that should answer has no session.
    SignedOut,
    /// The account has no credit or reached its limit.
    LimitReached,
    /// The model or address does not exist.
    NotFound,
    /// The server could not be reached in time.
    Unreachable,
    /// The model declined to answer.
    Declined,
    /// Anything else, in the server's own words.
    Failed(String),
}

/// Answers questions with a language model.
pub trait Brain {
    /// Sends the prompt to its host, and nowhere else, and returns the text.
    fn complete(&self, prompt: &Prompt, key: &str) -> impl Future<Output = Result<String, BrainError>> + Send;
    /// Lists the models the key can use, which also proves that it works.
    fn models(&self, settings: &BrainSettings, key: &str) -> impl Future<Output = Result<Vec<String>, BrainError>> + Send;
}
