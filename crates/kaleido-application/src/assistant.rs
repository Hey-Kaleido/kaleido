//! One request at a time: understood, confirmed, carried out and told. Knows no screen: it takes events and returns what to do.
use jiff::{Timestamp, ZonedDateTime};
use kaleido_domain::{Answers, Command, FORGET_AFTER_SECONDS, Mind, Question, Reply, AnswerShape, Step, SystemTool, Verdict, interpret_steps};
use std::collections::VecDeque;

/// Copied text longer than this is not sent to a model.
const LONGEST_COPY: usize = 20_000;
/// A second Return this soon after the first is a slip, not an answer.
const SLIP_MILLISECONDS: i64 = 600;
const RESULT_SECONDS: i64 = 4;

/// Seconds of silence after which the microphone closes. Holding a key only has a limit.
pub fn listening_seconds(is_holding: bool, has_heard: bool) -> f64 {
    match (is_holding, has_heard) {
        (true, _) => 60.0,
        (false, false) => 8.0,
        (false, true) => 1.6,
    }
}

/// How a request ended. The native app puts it into words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// It happened and the screen already shows it.
    Quiet,
    /// It happened, with nothing to add.
    Done,
    /// The reminder is in the user's list.
    ReminderSaved,
    /// The event is in the user's calendar.
    EventAdded,
    /// The note exists.
    NoteSaved,
    /// The computer will not sleep.
    StaysAwake,
    /// The session ended; a rule may still keep the computer awake.
    AwakeEnded,
    /// The countdown began.
    TimerSet {
        /// Length in minutes.
        minutes: u32,
    },
    /// The countdown was cancelled.
    TimerCancelled,
    /// The agenda is on screen.
    DayShown,
    /// The microphone changed.
    Microphone {
        /// Whether it hears now.
        is_on: bool,
    },
    /// A text was copied; it is the answer when `is_answer`.
    Copied {
        /// What was copied.
        text: String,
        /// Whether to show it whole.
        is_answer: bool,
    },
    /// Something the native app already put into words, such as the battery left.
    Told {
        /// The words.
        text: String,
    },
    /// Files that match a search, best first.
    Files {
        /// Their paths.
        paths: Vec<String>,
    },
    /// Several apps fit and the user must choose.
    Choices {
        /// The apps.
        apps: Vec<AppOption>,
    },
    /// Nothing has that name.
    NotFound {
        /// What was looked for.
        name: String,
    },
    /// No file has that name.
    NoFiles,
    /// The window has no text.
    NoText,
    /// Nothing was copied.
    NothingCopied,
    /// What was copied is too long.
    CopiedTooLong,
    /// Nobody spoke.
    NothingHeard,
    /// Kaleido was asked to talk when it should not.
    KeepsQuiet,
    /// A time is missing.
    NeedsTime,
    /// A subject is missing.
    NeedsTitle,
    /// Something went wrong, in words of the native app.
    Problem {
        /// The words.
        text: String,
    },
}

impl Outcome {
    /// What to tell after a tool did its work and returned nothing.
    pub fn of(tool: &SystemTool) -> Self {
        match tool {
            SystemTool::CreateNote { .. } => Self::NoteSaved,
            SystemTool::MuteMicrophone { on } => Self::Microphone { is_on: !on },
            _ => Self::Done,
        }
    }

    /// What to tell after a tool copied `text`. Words read from the screen are the answer; a color is not.
    pub fn of_copy(tool: &SystemTool, text: String) -> Self {
        if text.is_empty() { Self::NoText } else { Self::Copied { text, is_answer: matches!(tool, SystemTool::ReadScreen) } }
    }

    /// Whether something is missing or failed.
    pub fn is_problem(&self) -> bool {
        matches!(
            self,
            Self::NotFound { .. } | Self::NoFiles | Self::NoText | Self::NothingCopied | Self::CopiedTooLong | Self::NothingHeard | Self::KeepsQuiet
                | Self::NeedsTime | Self::NeedsTitle | Self::Problem { .. }
        )
    }
}

/// An installed app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppOption {
    /// Name on screen.
    pub name: String,
    /// Where it is.
    pub path: String,
}

/// Everything the screen shows about the current request.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AssistantState {
    /// Request waiting for a yes.
    pub pending: Option<Command>,
    /// Result of the last request.
    pub feedback: Option<Outcome>,
    /// What the model answered, in Markdown.
    pub answer: Option<String>,
    /// Files found by the last search.
    pub files: Vec<String>,
    /// Apps that fit a name.
    pub choices: Vec<AppOption>,
    /// Whether the texts copied lately are on screen.
    pub shows_clips: bool,
    /// Whether to show the weather.
    pub shows_weather: bool,
    /// Whether the list of abilities is on screen.
    pub shows_help: bool,
    /// A question that no command covers and no model can answer yet.
    pub unanswered: Option<String>,
    /// Whether a request is being carried out.
    pub is_working: bool,
    /// Whether the model is writing.
    pub is_thinking: bool,
}

impl AssistantState {
    /// Whether the result does not fit in the closed island.
    pub fn needs_room(&self) -> bool {
        self.pending.is_some() || self.shows_card() || self.feedback.as_ref().is_some_and(Outcome::is_problem)
    }

    /// Whether there is nothing to drop.
    pub fn is_empty(&self) -> bool {
        self.pending.is_none() && self.feedback.is_none() && !self.is_thinking && !self.shows_card()
    }

    fn shows_card(&self) -> bool {
        self.answer.is_some() || self.unanswered.is_some() || !self.files.is_empty() || !self.choices.is_empty() || self.shows_help || self.shows_clips || self.shows_weather
    }
}

/// Something that happened outside.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssistantEvent {
    /// The user sent a request.
    Submitted {
        /// The words.
        text: String,
        /// Whether they were said.
        by_voice: bool,
        /// What can understand it.
        mind: Mind,
    },
    /// The user pressed Return: sends the text, or accepts the proposal.
    Returned {
        /// The words.
        text: String,
        /// What can understand it.
        mind: Mind,
    },
    /// The user accepted the proposal.
    Confirmed,
    /// The text field changed, by hand or not.
    Edited {
        /// What it says now.
        text: String,
    },
    /// The user dropped the request.
    Cancelled,
    /// The copied text the core asked for.
    CopiedRead {
        /// The question about it.
        question: String,
        /// The text, if any.
        text: Option<String>,
    },
    /// The model of this computer thought the request over.
    Reasoned {
        /// The one of [`AssistantEffect::Reason`].
        attempt: u64,
        /// What it came to; none when it could not think.
        verdict: Option<Verdict>,
    },
    /// The model answered.
    Answered {
        /// The one of [`AssistantEffect::Ask`].
        attempt: u64,
        /// What it said.
        reply: Reply,
    },
    /// The model did not answer.
    AnswerFailed {
        /// The one of [`AssistantEffect::Ask`].
        attempt: u64,
        /// Why, in words of the native app.
        reason: String,
    },
    /// A command ended.
    Performed {
        /// How.
        outcome: Outcome,
    },
    /// The user chose one app among several.
    Chose {
        /// Its name.
        name: String,
    },
    /// The voice said a number.
    Counted {
        /// The number as people write it.
        text: String,
    },
    /// Something started elsewhere ended.
    Reported {
        /// How.
        outcome: Outcome,
    },
    /// Time passed.
    Ticked,
}

/// What the native app must do, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssistantEffect {
    /// Stop talking.
    Hush,
    /// Empty the text field.
    ClearInput,
    /// Read the copied text and send [`AssistantEvent::CopiedRead`].
    ReadCopied {
        /// The question about it.
        question: String,
    },
    /// Think the request over on this computer and send [`AssistantEvent::Reasoned`].
    Reason {
        /// Goes back with the verdict, so a late one is dropped.
        attempt: u64,
        /// The request.
        request: String,
    },
    /// Ask the model and send how it ended.
    Ask {
        /// Goes back with the answer, so a late one is dropped.
        attempt: u64,
        /// The question.
        question: Question,
    },
    /// Carry out a command and send [`AssistantEvent::Performed`].
    Perform {
        /// The command.
        command: Command,
        /// The words that asked for it.
        request: String,
    },
    /// Say a text out loud, if the rules allow it.
    Say {
        /// The text.
        text: String,
        /// Whether the question was spoken.
        by_voice: bool,
        /// Whether the user asked to hear all of it.
        is_whole: bool,
    },
    /// Say the words of the result on screen, if the rules allow it.
    SayFeedback,
    /// The timer, the settings or the awake session changed here: read them again.
    Refresh,
}

/// The current request.
#[derive(Debug, Default)]
pub struct Assistant {
    view: AssistantState,
    request: String,
    submitted: Option<String>,
    by_voice: bool,
    mind: Mind,
    running: Option<(Command, bool)>,
    /// Steps left, and whether the model read them.
    steps: VecDeque<(Step, bool)>,
    /// When the answering model last saw copied text, which could be steering it.
    read_copied_at: Option<Timestamp>,
    told: Vec<String>,
    proposed_at: Option<Timestamp>,
    clears_at: Option<Timestamp>,
    attempt: u64,
    is_forgetting: bool,
}

impl Assistant {
    /// What the screen shows.
    pub fn view(&self) -> &AssistantState {
        &self.view
    }

    /// Whether the user dropped a conversation, so the model must forget it. True once.
    pub fn take_forgetting(&mut self) -> bool {
        let is_forgetting = std::mem::take(&mut self.is_forgetting);
        if is_forgetting {
            self.read_copied_at = None;
        }
        is_forgetting
    }

    /// Takes an event and returns what to do about it.
    pub fn handle(&mut self, event: AssistantEvent, clock: &ZonedDateTime) -> Vec<AssistantEffect> {
        let now = clock.timestamp();
        match event {
            AssistantEvent::Submitted { text, by_voice, mind } => self.submit(text, by_voice, mind, clock),
            AssistantEvent::Returned { text, mind } if self.view.pending.is_none() => self.submit(text, false, mind, clock),
            AssistantEvent::Returned { .. } => {
                let is_slip = self.proposed_at.is_some_and(|at| now.as_millisecond() - at.as_millisecond() <= SLIP_MILLISECONDS);
                if is_slip { Vec::new() } else { self.confirm() }
            }
            AssistantEvent::Confirmed => self.confirm(),
            AssistantEvent::Edited { text } => self.edit(&text),
            AssistantEvent::Cancelled => self.cancel(),
            AssistantEvent::CopiedRead { question, text } => self.read_copied(question, text, now),
            AssistantEvent::Reasoned { attempt, verdict } if self.takes(attempt) => self.follow(verdict, clock),
            AssistantEvent::Answered { attempt, reply } if self.takes(attempt) => self.answer(reply, now),
            AssistantEvent::AnswerFailed { attempt, reason } if self.takes(attempt) => self.show(Outcome::Problem { text: reason }, now),
            AssistantEvent::Reasoned { .. } | AssistantEvent::Answered { .. } | AssistantEvent::AnswerFailed { .. } => Vec::new(),
            AssistantEvent::Performed { outcome } => self.performed(outcome, now),
            AssistantEvent::Chose { name } => {
                let mut effects = self.clear();
                effects.extend(self.run(Command::System { tool: SystemTool::OpenApp { name, role: None } }, false));
                effects
            }
            AssistantEvent::Counted { text } => {
                self.view.answer = Some(text);
                Vec::new()
            }
            AssistantEvent::Reported { outcome } => self.show(outcome, now),
            AssistantEvent::Ticked => {
                if self.clears_at.is_some_and(|at| at <= now) {
                    self.clears_at = None;
                    self.view.feedback.take_if(|feedback| !feedback.is_problem());
                }
                Vec::new()
            }
        }
    }

    fn submit(&mut self, text: String, by_voice: bool, mind: Mind, now: &ZonedDateTime) -> Vec<AssistantEffect> {
        let request = text.trim().to_owned();
        if request.is_empty() || self.view.is_working {
            return Vec::new();
        }
        let mut effects = self.clear();
        (self.by_voice, self.mind, self.submitted) = (by_voice, mind, Some(text));
        self.request.clone_from(&request);
        self.view.pending = None;
        if mind.is_literal() {
            effects.extend(self.read_literally(now));
        } else if mind.reasons {
            self.attempt += 1;
            (self.view.is_thinking, self.view.is_working) = (true, true);
            effects.push(AssistantEffect::Reason { attempt: self.attempt, request });
        } else {
            effects.extend(self.think(request, None, AnswerShape::Words));
        }
        effects
    }

    /// Reads the request word for word. Only for when no model is in use.
    fn read_literally(&mut self, now: &ZonedDateTime) -> Vec<AssistantEffect> {
        let request = self.request.clone();
        let steps = interpret_steps(&request, now);
        match steps.first().map(|step| &step.command) {
            None | Some(Command::Unknown) => self.think(request, None, AnswerShape::Words),
            Some(_) => self.start(steps, now),
        }
    }

    fn start(&mut self, steps: Vec<Step>, now: &ZonedDateTime) -> Vec<AssistantEffect> {
        self.steps = steps.into_iter().map(|step| (step, false)).collect();
        self.advance(now.timestamp())
    }

    /// A model that could not think is never replaced by a guess from the words.
    fn follow(&mut self, verdict: Option<Verdict>, now: &ZonedDateTime) -> Vec<AssistantEffect> {
        match verdict {
            Some(Verdict::Act { steps }) => self.start(steps, now),
            Some(Verdict::Answer { shape }) => self.think(self.request.clone(), None, shape),
            None => self.think(self.request.clone(), None, AnswerShape::Words),
        }
    }

    fn confirm(&mut self) -> Vec<AssistantEffect> {
        if self.view.is_working {
            return Vec::new();
        }
        self.view.pending.clone().map(|command| self.run(command, false)).unwrap_or_default()
    }

    /// Typing again discards a proposal. The field also reports text that nobody typed.
    fn edit(&mut self, text: &str) -> Vec<AssistantEffect> {
        if self.submitted.as_deref() == Some(text) {
            return Vec::new();
        }
        self.submitted = None;
        if self.view.pending.take().is_some() {
            self.steps.clear();
        }
        // Emptying the field after a success keeps its message.
        if text.is_empty() { Vec::new() } else { self.clear() }
    }

    fn cancel(&mut self) -> Vec<AssistantEffect> {
        self.is_forgetting = self.view.answer.is_some() || self.view.is_thinking;
        self.view.pending = None;
        self.clear()
    }

    /// Removes every result. An answer still on its way will be dropped.
    fn clear(&mut self) -> Vec<AssistantEffect> {
        let is_working = self.view.is_working && !self.view.is_thinking;
        if self.view.is_thinking {
            self.attempt += 1;
        }
        self.view = AssistantState { pending: self.view.pending.take(), is_working, ..Default::default() };
        self.clears_at = None;
        self.steps.clear();
        self.told.clear();
        vec![AssistantEffect::Hush]
    }

    /// Starts the next step, or proposes it when it needs a yes.
    fn advance(&mut self, now: Timestamp) -> Vec<AssistantEffect> {
        let Some((step, is_understood)) = self.steps.pop_front() else { return Vec::new() };
        self.request = step.words;
        if step.command == Command::AskAboutClipboard {
            return vec![AssistantEffect::ReadCopied { question: self.request.clone() }];
        }
        let needs_yes = step.command.needs_confirmation() || (is_understood && self.is_wary(now));
        if needs_yes { self.propose(step.command, now) } else { self.run(step.command, is_understood) }
    }

    /// While the answering model remembers copied text, whatever it wants to do waits for a yes.
    fn is_wary(&self, now: Timestamp) -> bool {
        self.read_copied_at.is_some_and(|at| now.as_second() - at.as_second() <= FORGET_AFTER_SECONDS)
    }

    fn propose(&mut self, command: Command, now: Timestamp) -> Vec<AssistantEffect> {
        self.view.pending = Some(command);
        self.proposed_at = Some(now);
        Vec::new()
    }

    fn think(&mut self, text: String, copied: Option<String>, shape: AnswerShape) -> Vec<AssistantEffect> {
        if self.mind.answers == Answers::Nobody {
            self.view.unanswered = Some(text);
            return Vec::new();
        }
        self.attempt += 1;
        (self.view.is_thinking, self.view.is_working) = (true, true);
        vec![AssistantEffect::Ask { attempt: self.attempt, question: Question { text, copied, by_voice: self.by_voice, shape } }]
    }

    fn read_copied(&mut self, question: String, text: Option<String>, now: Timestamp) -> Vec<AssistantEffect> {
        match text.filter(|text| !text.is_empty()) {
            None => self.show(Outcome::NothingCopied, now),
            Some(text) if text.chars().count() > LONGEST_COPY => self.show(Outcome::CopiedTooLong, now),
            Some(text) => {
                self.read_copied_at = Some(now);
                self.think(question, Some(text), AnswerShape::Words)
            }
        }
    }

    fn takes(&mut self, attempt: u64) -> bool {
        let is_current = self.view.is_thinking && attempt == self.attempt;
        if is_current {
            (self.view.is_thinking, self.view.is_working) = (false, false);
        }
        is_current
    }

    fn answer(&mut self, reply: Reply, now: Timestamp) -> Vec<AssistantEffect> {
        // Each answer keeps the conversation, and what it read, alive for longer.
        if self.is_wary(now) {
            self.read_copied_at = Some(now);
        }
        match reply {
            Reply::Say { text, aloud } => {
                self.view.answer = Some(text.clone());
                let mut effects = vec![AssistantEffect::ClearInput, AssistantEffect::Say { text, by_voice: self.by_voice, is_whole: aloud }];
                effects.extend(self.advance(now));
                effects
            }
            Reply::Propose { command } => self.plan(vec![command], now),
            Reply::Plan { commands } => self.plan(commands, now),
        }
    }

    /// What the model read goes before the steps still waiting.
    fn plan(&mut self, commands: Vec<Command>, now: Timestamp) -> Vec<AssistantEffect> {
        let words = self.request.clone();
        for command in commands.into_iter().rev() {
            self.steps.push_front((Step { command, words: words.clone() }, true));
        }
        self.advance(now)
    }

    /// `is_understood` marks what the model already read, so it is not asked again.
    fn run(&mut self, command: Command, is_understood: bool) -> Vec<AssistantEffect> {
        self.view.is_working = true;
        self.running = Some((command.clone(), is_understood));
        vec![AssistantEffect::Perform { command, request: self.request.clone() }]
    }

    fn performed(&mut self, outcome: Outcome, now: Timestamp) -> Vec<AssistantEffect> {
        let Some((command, is_understood)) = self.running.take() else { return Vec::new() };
        self.view.is_working = false;
        // The name may be a way of speaking that the model understands.
        let is_name = matches!(command, Command::System { tool: SystemTool::OpenApp { .. } });
        if matches!(outcome, Outcome::NotFound { .. }) && is_name && !is_understood && self.mind.answers == Answers::Outside {
            return self.think(self.request.clone(), None, AnswerShape::Words);
        }
        let has_doubt = matches!(outcome, Outcome::Choices { .. });
        if outcome.is_problem() {
            // A proposal that failed can be accepted again, and then the rest follows.
            if self.view.pending.is_none() {
                self.steps.clear();
            }
            return self.show(outcome, now);
        }
        let mut effects = Vec::new();
        self.view.pending = None;
        match command {
            Command::Show { text } => {
                self.view.answer = Some(text.clone());
                effects.push(AssistantEffect::Say { text, by_voice: self.by_voice, is_whole: false });
            }
            Command::Help => self.view.shows_help = true,
            Command::ShowClips => self.view.shows_clips = true,
            Command::ShowWeather => self.view.shows_weather = true,
            _ => {}
        }
        if has_doubt {
            self.steps.clear();
        }
        if !self.steps.is_empty() {
            if let Outcome::Told { text } = outcome {
                self.told.push(text);
            } else {
                effects.extend(self.show(outcome, now));
            }
            effects.extend(self.advance(now));
            return effects;
        }
        let outcome = self.with_told(outcome);
        let is_worth_saying = matches!(outcome, Outcome::Told { .. } | Outcome::TimerSet { .. });
        effects.extend(self.show(outcome, now));
        if is_worth_saying && self.by_voice {
            effects.push(AssistantEffect::SayFeedback);
        }
        effects.push(AssistantEffect::ClearInput);
        effects
    }

    /// Adds what earlier steps found out, so a later one does not hide it.
    fn with_told(&mut self, outcome: Outcome) -> Outcome {
        let mut told = std::mem::take(&mut self.told);
        match outcome {
            Outcome::Told { text } => told.push(text),
            Outcome::Quiet | Outcome::Done if !told.is_empty() => {}
            other => return other,
        }
        Outcome::Told { text: told.join(" ") }
    }

    fn show(&mut self, outcome: Outcome, now: Timestamp) -> Vec<AssistantEffect> {
        self.view.feedback = None;
        self.clears_at = None;
        match outcome {
            Outcome::Quiet => return Vec::new(),
            Outcome::Files { paths } if paths.is_empty() => self.view.feedback = Some(Outcome::NoFiles),
            Outcome::Files { paths } => self.view.files = paths,
            Outcome::Choices { apps } => self.view.choices = apps,
            outcome => {
                if let Outcome::Copied { text, is_answer: true } = &outcome {
                    self.view.answer = Some(text.clone());
                }
                if !outcome.is_problem() {
                    self.clears_at = Some(Timestamp::from_second(now.as_second() + RESULT_SECONDS).unwrap_or(now));
                }
                self.view.feedback = Some(outcome);
            }
        }
        Vec::new()
    }
}
