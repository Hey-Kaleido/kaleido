use crate::assistant::{Assistant, AssistantEffect, AssistantEvent, AssistantState, Outcome};
use crate::crew::{Crew, CrewNews};
use crate::ports::{Clock, JournalStore, PresenceKeeper, RunningApps, SettingsStore, SleepGuard};
use jiff::{Timestamp, ToSpan};
use std::collections::VecDeque;
use kaleido_domain::{AgentAsk, AgentSession, AgentStatus, Todo, Call, Clip, Clips, SpeechMoment, in_meeting, spoken, Conversation, Prompt, Question, Reply, DayMosaic, Journal, PieceKind, Inbox, Notice, NoticeKind, AwakeReason, AwakeSpan, AwakeState, Command, MediaReading, Meeting, MissingDetail, NowPlaying, PillFocus, PillInputs, Settings, TimerState, interpret, next_meeting, pill_focus, remaining_today};

/// How long the closed island spells the latest news out.
const FLASH_SECONDS: i64 = 6;
/// How long a completed reminder can be brought back.
const UNDO_SECONDS: i64 = 8;

/// Owns the awake session and the user's settings.
pub struct Engine<P> {
    ports: P,
    settings: Settings,
    manual: Option<Option<Timestamp>>,
    held: Option<bool>,
    state: AwakeState,
    timer: TimerState,
    agents_working: bool,
    media: Option<NowPlaying>,
    meetings: Vec<Meeting>,
    inbox: Inbox,
    journal: Journal,
    conversation: Conversation,
    clips: Clips,
    call: Option<Call>,
    on_air: bool,
    downloading: bool,
    assistant: Assistant,
    crew: Crew,
    flash: Option<(String, Timestamp)>,
    completed: Option<(Todo, Timestamp)>,
    chat: ChatWindow,
}

/// Whether the chat of the user's stream is on screen. A stream opens it and closes it again.
#[derive(Debug, Default)]
struct ChatWindow {
    is_open: bool,
    was_live: bool,
    came_with_stream: bool,
}

impl<P: Clock + SleepGuard + PresenceKeeper + RunningApps + SettingsStore + JournalStore> Engine<P> {
    /// Loads settings and applies any rule that already holds.
    pub fn new(ports: P) -> Self {
        let settings = ports.load();
        let journal = ports.load_journal();
        let mut engine = Self {
            ports,
            settings,
            manual: None,
            held: None,
            state: AwakeState::default(),
            timer: TimerState::Off,
            agents_working: false,
            media: None,
            meetings: Vec::new(),
            inbox: Inbox::default(),
            journal,
            conversation: Conversation::default(),
            clips: Clips::default(),
            call: None,
            on_air: false,
            downloading: false,
            assistant: Assistant::default(),
            crew: Crew::default(),
            flash: None,
            completed: None,
            chat: ChatWindow::default(),
        };
        engine.evaluate();
        engine
    }

    /// Result of the last evaluation.
    pub fn state(&self) -> &AwakeState {
        &self.state
    }

    /// Current preferences.
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Saves preferences and applies them at once.
    pub fn update_settings(&mut self, settings: Settings) {
        let channel_changed = self.settings.chat_channel != settings.chat_channel;
        self.ports.save(&settings);
        self.settings = settings;
        if channel_changed {
            self.show_chat(!self.settings.chat_channel.is_empty());
        }
        if !self.settings.keeps_clips {
            self.clips.clear();
        }
        self.evaluate();
    }

    /// Starts a manual session and remembers its span.
    pub fn start(&mut self, span: AwakeSpan) {
        self.manual = Some(span.deadline(&self.ports.now()));
        self.update_settings(Settings { last_span: span, ..self.settings.clone() });
    }

    /// Ends the manual session. Rules that still apply keep the machine awake.
    pub fn stop(&mut self) {
        self.manual = None;
        self.evaluate();
    }

    /// Moves the end of a timed session later. Does nothing to an open-ended one.
    pub fn extend(&mut self) {
        if let Some(Some(until)) = self.manual {
            self.manual = Some(until.checked_add(i64::from(self.settings.extend_minutes).minutes()).ok());
            self.evaluate();
        }
    }

    /// Ends the manual session, or repeats the last one.
    pub fn toggle(&mut self) {
        if self.manual.is_some() { self.stop() } else { self.start(self.settings.last_span) }
    }

    /// Call about once per second.
    pub fn tick(&mut self) {
        self.evaluate();
        let idle_limit = f64::from(self.settings.presence_idle_seconds);
        if self.state.presence_active && self.ports.is_authorized() && self.ports.seconds_since_input() >= idle_limit {
            self.ports.nudge();
        }
    }

    /// The current moment.
    pub fn now(&self) -> jiff::ZonedDateTime {
        self.ports.now()
    }

    /// What the screen shows about the current request.
    pub fn assistant(&self) -> &AssistantState {
        self.assistant.view()
    }

    /// Takes an event about the current request and returns what is left for the native app.
    pub fn assist(&mut self, event: AssistantEvent) -> Vec<AssistantEffect> {
        let effects = self.assistant.handle(event, &self.ports.now());
        if self.assistant.take_forgetting() {
            self.conversation.clear();
        }
        let mut left = Vec::new();
        let mut waiting = VecDeque::from(effects);
        while let Some(effect) = waiting.pop_front() {
            let outcome = match &effect {
                AssistantEffect::Perform { command, .. } => self.perform(command),
                _ => None,
            };
            match outcome {
                Some(outcome) => {
                    left.push(AssistantEffect::Refresh);
                    // The next step may be one of these too.
                    let next = self.assistant.handle(AssistantEvent::Performed { outcome }, &self.ports.now());
                    next.into_iter().rev().for_each(|effect| waiting.push_front(effect));
                }
                None => left.push(effect),
            }
        }
        left
    }

    /// Carries out what needs nothing from the operating system; none for the rest.
    fn perform(&mut self, command: &Command) -> Option<Outcome> {
        match command {
            Command::StartAwake { span } => {
                self.start(*span);
                Some(Outcome::StaysAwake)
            }
            Command::StopAwake => {
                self.stop();
                Some(Outcome::AwakeEnded)
            }
            Command::StartTimer { minutes } => {
                self.start_timer(*minutes);
                Some(Outcome::TimerSet { minutes: *minutes })
            }
            Command::StopTimer => {
                self.stop_timer();
                Some(Outcome::TimerCancelled)
            }
            Command::SetTheme { theme } => {
                self.update_settings(Settings { theme: *theme, ..self.settings.clone() });
                Some(Outcome::Done)
            }
            Command::Show { .. } | Command::Help | Command::ShowClips => Some(Outcome::Quiet),
            Command::Incomplete { missing: MissingDetail::Time } => Some(Outcome::NeedsTime),
            Command::Incomplete { missing: MissingDetail::Title } => Some(Outcome::NeedsTitle),
            _ => None,
        }
    }

    /// Understands a sentence without executing it.
    pub fn interpret(&self, input: &str) -> Command {
        interpret(input, &self.ports.now())
    }

    /// Builds the request for a question the commands do not cover.
    pub fn ask(&mut self, question: Question) -> Prompt {
        let by_voice = question.by_voice && self.settings.speech.enabled;
        self.conversation.ask(Question { by_voice, ..question }, &self.settings.brain, &self.settings.name, &self.ports.now())
    }

    /// Reads the model's answer. A proposal is returned, never carried out.
    pub fn answer(&mut self, question: String, answer: &str, about_copied: bool) -> Reply {
        self.conversation.answer(question, answer, about_copied, &self.settings.name, &self.ports.now())
    }

    /// Forgets the conversation.
    pub fn forget_conversation(&mut self) {
        self.conversation.clear();
    }

    /// What to say out loud about an answer, piece by piece; nothing when silence is better.
    /// `asked_aloud` means that the user asked to hear all of it.
    pub fn spoken(&self, text: &str, asked_by_voice: bool, asked_aloud: bool, is_muted: bool) -> Vec<String> {
        let in_meeting = self.call.is_some() || in_meeting(&self.meetings, self.ports.now().timestamp());
        spoken(text, &self.settings.speech, SpeechMoment { asked_by_voice, asked_aloud, in_meeting, is_muted })
    }

    /// Remembers a copied text, if the user wants that.
    pub fn record_clip(&mut self, text: String, is_secret: bool) {
        if self.settings.keeps_clips {
            self.clips.record(text, is_secret, self.ports.now().timestamp());
        }
    }

    /// Copied texts, newest first.
    pub fn clips(&self) -> &[Clip] {
        self.clips.items()
    }

    /// Forgets one copied text.
    pub fn forget_clip(&mut self, id: u64) {
        self.clips.forget(id);
    }

    /// Forgets every copied text.
    pub fn clear_clips(&mut self) {
        self.clips.clear();
    }

    /// Stores the call the user is in; none outside a call.
    pub fn record_call(&mut self, call: Option<Call>) {
        self.call = call;
    }

    /// Tells whether a file is being downloaded.
    pub fn set_downloading(&mut self, downloading: bool) {
        self.downloading = downloading;
    }

    /// Stores whether the screen is being recorded or shown live.
    pub fn set_on_air(&mut self, on_air: bool) {
        self.on_air = on_air;
    }

    /// Current countdown.
    pub fn timer(&self) -> TimerState {
        self.timer
    }

    /// Starts a countdown, replacing any other.
    pub fn start_timer(&mut self, minutes: u32) {
        self.timer = TimerState::start(minutes, self.ports.now().timestamp());
    }

    /// Pauses or resumes the countdown.
    pub fn toggle_timer(&mut self) {
        let now = self.ports.now().timestamp();
        self.timer = match self.timer {
            TimerState::Running { .. } => self.timer.pause(now),
            other => other.resume(now),
        };
    }

    /// Cancels the countdown.
    pub fn stop_timer(&mut self) {
        self.timer = TimerState::Off;
    }

    /// True once, when the timer runs out.
    pub fn take_finished_timer(&mut self) -> bool {
        let due = self.timer.is_due(self.ports.now().timestamp());
        if due {
            self.timer = TimerState::Off;
            self.record_piece(PieceKind::Focus);
            self.post_notice(NoticeKind::TimerFinished, "timer".into(), String::new(), String::new());
        }
        due
    }

    /// Follows the coding agents: keeps their news and tells the island what to do.
    pub fn follow_agents(&mut self, sessions: &[AgentSession], asks: &[AgentAsk]) -> Vec<CrewNews> {
        let (changed, news) = self.crew.follow(sessions, asks);
        for session in changed {
            let (source, subject, detail) = (session.id.clone(), session.name().to_owned(), session.detail.clone());
            match session.status {
                AgentStatus::Finished => {
                    self.record_piece(PieceKind::Agent);
                    self.post_notice(NoticeKind::AgentFinished, source, subject, detail);
                }
                AgentStatus::Failed => self.post_notice(NoticeKind::AgentFailed, source, subject, String::new()),
                AgentStatus::InTerminal => self.post_notice(NoticeKind::AgentWaitsInTerminal, source, subject, detail),
                AgentStatus::Idle | AgentStatus::Working | AgentStatus::NeedsYou => self.resolve_notice(&source),
            }
        }
        self.agents_working = sessions.iter().any(|session| session.status == AgentStatus::Working);
        self.evaluate();
        news
    }

    /// The user sent a session back to its terminal, so its next status is not news.
    pub fn hand_over_agent(&mut self, session: String) {
        self.crew.hand_over(session);
    }

    /// Remembers a completed reminder, which can be brought back for a few seconds.
    pub fn complete_todo(&mut self, todo: Todo) {
        self.record_piece(PieceKind::Todo);
        self.completed = Some((todo, self.after(UNDO_SECONDS)));
    }

    /// The reminder that can still be brought back.
    pub fn undoable_todo(&self) -> Option<&Todo> {
        let now = self.ports.now().timestamp();
        self.completed.as_ref().filter(|(_, until)| now < *until).map(|(todo, _)| todo)
    }

    /// The reminder is back: it no longer counts as done.
    pub fn undo_todo(&mut self) {
        if self.completed.take().is_some() {
            self.undo_piece(PieceKind::Todo);
        }
    }

    /// Whether the chat of the stream is on screen.
    pub fn is_chat_open(&self) -> bool {
        self.chat.is_open
    }

    /// Shows or hides the chat. False when it cannot be shown because no channel is known.
    pub fn show_chat(&mut self, on: bool) -> bool {
        let has_channel = !self.settings.chat_channel.is_empty();
        self.chat.came_with_stream = false;
        self.chat.is_open = on && has_channel;
        !on || has_channel
    }

    /// Opens the chat when the stream starts, and closes it at the end if nobody else opened it.
    pub fn follow_stream(&mut self, is_live: bool) {
        if is_live == self.chat.was_live {
            return;
        }
        self.chat.was_live = is_live;
        if is_live && !self.chat.is_open && !self.settings.chat_channel.is_empty() {
            (self.chat.is_open, self.chat.came_with_stream) = (true, true);
        }
        if !is_live && self.chat.came_with_stream {
            self.show_chat(false);
        }
    }

    /// Changes the clock time offered as "until", and the session that uses it.
    pub fn set_until(&mut self, minute: u16) {
        self.update_settings(Settings { until_minute: minute, ..self.settings.clone() });
        if self.manual.is_some() && matches!(self.settings.last_span, AwakeSpan::UntilMinute(_)) {
            self.start(AwakeSpan::UntilMinute(minute));
        }
    }

    fn after(&self, seconds: i64) -> Timestamp {
        let now = self.ports.now().timestamp();
        Timestamp::from_second(now.as_second() + seconds).unwrap_or(now)
    }

    /// Stores what the system says is playing and returns the clean version.
    pub fn record_media(&mut self, reading: Option<MediaReading>) -> Option<&NowPlaying> {
        self.media = reading.and_then(NowPlaying::new);
        self.media.as_ref()
    }

    /// Replaces the known calendar events.
    pub fn set_meetings(&mut self, meetings: Vec<Meeting>) {
        self.meetings = meetings;
    }

    /// The next timed event, including one that began moments ago.
    pub fn next_meeting(&self) -> Option<&Meeting> {
        next_meeting(&self.meetings, self.ports.now().timestamp())
    }

    /// Events of today that have not ended.
    pub fn remaining_meetings(&self) -> Vec<&Meeting> {
        remaining_today(&self.meetings, &self.ports.now())
    }

    /// Keeps news until the user dismisses it.
    pub fn post_notice(&mut self, kind: NoticeKind, source: String, subject: String, detail: String) {
        self.flash = Some((source.clone(), self.after(FLASH_SECONDS)));
        self.inbox.post(Notice { id: 0, kind, source, subject, detail, at: self.ports.now().timestamp(), is_seen: false });
    }

    /// News not dismissed yet, newest first.
    pub fn notices(&self) -> Vec<Notice> {
        self.inbox.notices(self.ports.now().timestamp())
    }

    /// The latest news, for the few seconds the closed island spells it out.
    pub fn flash(&self) -> Option<Notice> {
        let now = self.ports.now().timestamp();
        let (source, _) = self.flash.as_ref().filter(|(_, until)| now < *until)?;
        self.notices().into_iter().find(|notice| notice.source == *source)
    }

    /// Marks all news as seen without removing it.
    pub fn mark_notices_seen(&mut self) {
        self.flash = None;
        self.inbox.mark_seen();
    }

    /// Removes one notice.
    pub fn dismiss_notice(&mut self, id: u64) {
        self.inbox.dismiss(id);
    }

    /// The user is back with this source: its news is seen, and nothing waits in its terminal any more.
    pub fn resolve_notice(&mut self, source: &str) {
        self.flash.take_if(|(latest, _)| latest == source);
        self.inbox.resolve(source);
        self.inbox.see(source);
    }

    /// Removes all news.
    pub fn clear_notices(&mut self) {
        self.inbox.clear();
    }

    /// Remembers that something got done.
    pub fn record_piece(&mut self, kind: PieceKind) {
        if self.journal.record(kind, &self.ports.now()) {
            self.ports.save_journal(&self.journal);
        }
    }

    /// Takes back today's latest piece of a kind.
    pub fn undo_piece(&mut self, kind: PieceKind) {
        self.journal.undo(kind, &self.ports.now());
        self.ports.save_journal(&self.journal);
    }

    /// What got done this week, Monday first.
    pub fn week(&self) -> Vec<DayMosaic> {
        self.journal.week(&self.ports.now())
    }

    /// True once a day, when the user is at the computer and wants a brief.
    pub fn take_brief(&mut self) -> bool {
        let is_here = self.ports.seconds_since_input() < 30.0;
        let is_due = self.settings.daily_brief && is_here && self.journal.take_brief(&self.ports.now());
        if is_due {
            self.ports.save_journal(&self.journal);
        }
        is_due
    }

    /// Picks what the collapsed pill shows.
    pub fn focus(&self) -> PillFocus {
        let inputs = PillInputs {
            next_event_start: self.next_meeting().map(|meeting| meeting.start),
            on_air: self.on_air,
            downloading: self.downloading,
            in_call: self.call.is_some(),
            music_playing: self.media.as_ref().is_some_and(|media| media.reading.is_playing),
            awake: self.state.is_awake(),
            timer_on: self.timer != TimerState::Off,
            agent_needs_you: self.crew.waits(),
            agents_working: self.agents_working,
        };
        pill_focus(inputs, self.ports.now().timestamp())
    }

    fn evaluate(&mut self) {
        let now = self.ports.now();
        if matches!(self.manual, Some(Some(until)) if until <= now.timestamp()) {
            self.manual = None;
        }
        let mut reasons: Vec<_> = self.manual.map(|until| AwakeReason::Manual { until }).into_iter().collect();
        if self.settings.app_rules_enabled {
            let running = self.ports.ids();
            let matching = self.settings.app_rules.iter().filter(|rule| running.contains(&rule.app_id));
            reasons.extend(matching.map(|rule| AwakeReason::App { name: rule.name.clone() }));
        }
        if self.settings.work_hours_enabled && self.settings.work_hours.contains(&now) {
            reasons.push(AwakeReason::WorkHours);
        }
        if self.settings.agents_keep_awake && self.agents_working {
            reasons.push(AwakeReason::Agents);
        }
        let presence_active = self.settings.presence_enabled && !reasons.is_empty();
        self.state = AwakeState { reasons, presence_active };

        let wanted = self.state.is_awake().then_some(self.settings.keep_display_awake);
        if wanted != self.held {
            match wanted {
                Some(display) => self.ports.hold(display),
                None => self.ports.release(),
            }
            self.held = wanted;
        }
    }
}
