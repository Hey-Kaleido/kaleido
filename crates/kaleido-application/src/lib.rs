//! Use cases. Talks to the outside world only through the ports below.
mod desk;
mod engine;
mod ports;

pub use desk::{AgentDesk, Closing};
pub use engine::Engine;
pub use ports::{
    Brain, BrainError, CallError, CallLink, CallObserver, ChatError, ChatObserver, Clock, JournalStore, LyricsError, LyricsSource, PresenceKeeper,
    ReleaseSource, RunningApps, SettingsStore, SleepGuard, StudioError, StudioLink, StudioObserver, UpdateError, UpdateObserver,
    VoiceError, VoiceMaker, VoicePackObserver,
};
