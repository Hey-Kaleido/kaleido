//! Use cases. Talks to the outside world only through the ports below.
mod assistant;
mod consult;
mod crew;
mod desk;
mod engine;
mod link;
mod lyrics_desk;
mod ports;
mod reasoning;
mod shelf;
mod volume_desk;
mod weather_desk;

pub use assistant::{AppOption, Assistant, AssistantEffect, AssistantEvent, AssistantState, Outcome, listening_seconds};
pub use consult::consult;
pub use crew::CrewNews;
pub use desk::{AgentDesk, Closing};
pub use engine::Engine;
pub use link::{Link, LinkState};
pub use lyrics_desk::{LyricsDesk, LyricsState};
pub use reasoning::think;
pub use shelf::Shelf;
pub use volume_desk::VolumeDesk;
pub use weather_desk::WeatherDesk;
pub use ports::{
    Brain, BrainError, CallError, CallLink, CallObserver, ChatError, ChatObserver, Clock, JournalStore, LocalModel, LyricsError, LyricsSource, MusicLookup, MusicLookupError, PresenceKeeper,
    ReleaseSource, RunningApps, SettingsStore, SleepGuard, StudioError, StudioLink, StudioObserver, UpdateError, UpdateObserver,
    VoiceError, VoiceMaker, VoicePackObserver, WeatherAnswer, WeatherError, WeatherSource,
};
