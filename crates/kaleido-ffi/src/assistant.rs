//! Restates the assistant for UniFFI so the application layer never depends on it.
use crate::KaleidoCore;
use kaleido_application::{AppOption, AssistantEffect, AssistantEvent, AssistantState, Outcome};
use kaleido_domain::{Answers, BrainProvider, Command, Mind, Question, Reply, SystemTool, Verdict};

#[uniffi::remote(Record)]
pub struct AppOption {
    pub name: String,
    pub path: String,
}

#[uniffi::remote(Enum)]
pub enum Outcome {
    Quiet,
    Done,
    ReminderSaved,
    EventAdded,
    NoteSaved,
    StaysAwake,
    AwakeEnded,
    TimerSet {
        minutes: u32,
    },
    TimerCancelled,
    DayShown,
    Microphone {
        is_on: bool,
    },
    Copied {
        text: String,
        is_answer: bool,
    },
    Told {
        text: String,
    },
    Files {
        paths: Vec<String>,
    },
    Choices {
        apps: Vec<AppOption>,
    },
    NotFound {
        name: String,
    },
    NoFiles,
    NoText,
    NothingCopied,
    CopiedTooLong,
    NothingHeard,
    KeepsQuiet,
    NeedsTime,
    NeedsTitle,
    Problem {
        text: String,
    },
}

#[uniffi::remote(Record)]
pub struct AssistantState {
    pub pending: Option<Command>,
    pub feedback: Option<Outcome>,
    pub answer: Option<String>,
    pub files: Vec<String>,
    pub choices: Vec<AppOption>,
    pub shows_clips: bool,
    pub shows_weather: bool,
    pub shows_help: bool,
    pub unanswered: Option<String>,
    pub is_working: bool,
    pub is_thinking: bool,
}

#[uniffi::remote(Enum)]
pub enum Answers {
    Nobody,
    Computer,
    Outside,
}

#[uniffi::remote(Record)]
pub struct Mind {
    pub reasons: bool,
    pub answers: Answers,
}

/// What understands a request right now.
#[uniffi::export]
pub fn brain_mind(provider: BrainProvider, has_local: bool, is_provider_ready: bool) -> Mind {
    Mind::of(provider, has_local, is_provider_ready)
}

#[uniffi::remote(Enum)]
pub enum AssistantEvent {
    Submitted {
        text: String,
        by_voice: bool,
        mind: Mind,
    },
    Returned {
        text: String,
        mind: Mind,
    },
    Confirmed,
    Edited {
        text: String,
    },
    Cancelled,
    CopiedRead {
        question: String,
        text: Option<String>,
    },
    Reasoned {
        attempt: u64,
        verdict: Option<Verdict>,
    },
    Answered {
        attempt: u64,
        reply: Reply,
    },
    AnswerFailed {
        attempt: u64,
        reason: String,
    },
    Performed {
        outcome: Outcome,
    },
    Chose {
        name: String,
    },
    Counted {
        text: String,
    },
    Reported {
        outcome: Outcome,
    },
    Ticked,
}

#[uniffi::remote(Enum)]
pub enum AssistantEffect {
    Hush,
    ClearInput,
    ReadCopied {
        question: String,
    },
    Reason {
        attempt: u64,
        request: String,
    },
    Ask {
        attempt: u64,
        question: Question,
    },
    Perform {
        command: Command,
        request: String,
    },
    Say {
        text: String,
        by_voice: bool,
        is_whole: bool,
    },
    SayFeedback,
    Refresh,
}

/// Whether a command always waits for a yes. Any other one is done right away.
#[uniffi::export]
pub fn needs_confirmation(command: Command) -> bool {
    command.needs_confirmation()
}

/// Whether something is missing or failed.
#[uniffi::export]
pub fn is_problem(outcome: Outcome) -> bool {
    outcome.is_problem()
}

/// What to tell after a tool did its work and returned nothing.
#[uniffi::export]
pub fn tool_outcome(tool: SystemTool) -> Outcome {
    Outcome::of(&tool)
}

/// What to tell after a tool copied `text`.
#[uniffi::export]
pub fn copy_outcome(tool: SystemTool, text: String) -> Outcome {
    Outcome::of_copy(&tool, text)
}

#[uniffi::export]
impl KaleidoCore {
    /// What the screen shows about the current request.
    pub fn assistant(&self) -> AssistantState {
        self.lock().assistant().clone()
    }

    /// Takes an event about the current request and returns what the app must do, in order.
    pub fn assist(&self, event: AssistantEvent) -> Vec<AssistantEffect> {
        self.lock().assist(event)
    }
}

/// Whether the result does not fit in the closed island.
#[uniffi::export]
pub fn assistant_needs_room(view: AssistantState) -> bool {
    view.needs_room()
}

/// Whether there is nothing to drop.
#[uniffi::export]
pub fn assistant_is_empty(view: AssistantState) -> bool {
    view.is_empty()
}

/// Seconds of silence after which the microphone closes.
#[uniffi::export]
pub fn listening_seconds(is_holding: bool, has_heard: bool) -> f64 {
    kaleido_application::listening_seconds(is_holding, has_heard)
}
