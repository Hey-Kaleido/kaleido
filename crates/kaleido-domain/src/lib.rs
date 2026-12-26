//! Pure business rules shared by every Kaleido app. No I/O.
/// Calendar events and reminders.
pub mod agenda;
/// Coding agents and their requests.
pub mod agents;
/// Why the computer stays awake.
pub mod awake;
/// Questions for a language model.
pub mod brain;
/// What the user can ask for.
pub mod command;
/// What the collapsed pill shows.
pub mod focus;
/// What got done each day.
pub mod journal;
/// What is playing.
pub mod media;
/// News kept until dismissed.
pub mod notice;
mod parser;
/// Preferences.
pub mod settings;
/// Countdown.
pub mod timer;
/// What the operating system can do on request.
pub mod tools;

pub use agenda::{Meeting, Todo, find_call_link, next_meeting, remaining_today};
pub use agents::{AgentAsk, AgentBoard, AgentChange, AgentDecision, AgentEvent, AgentKind, AgentQuestion, AgentSession, AgentStatus};
pub use awake::{AwakeReason, AwakeState};
pub use brain::{BrainProvider, BrainSettings, Conversation, Prompt, Reply, Turn};
pub use command::{Command, MissingDetail, MusicAction, When};
pub use focus::{PillFocus, PillInputs, pill_focus};
pub use journal::{DayMosaic, Journal, PieceKind};
pub use media::{MediaKind, MediaReading, NowPlaying};
pub use notice::{Inbox, Notice, NoticeKind};
pub use parser::interpret;
pub use settings::{AppRule, AwakeSpan, Module, Settings, WorkHours};
pub use timer::TimerState;
pub use tools::{Appearance, SearchPlace, SystemTool};
