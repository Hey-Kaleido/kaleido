//! Bridge between the Rust core and the native apps.
mod agents;
mod assistant;
mod brain;
mod call;
mod chat;
mod desks;
mod desktop;
mod drawing;
mod locale;
mod lyrics;
mod music;
mod pages;
mod reasoning;
mod shapes;
mod studio;
mod types;
mod updates;
mod voice;
mod weather;

use jiff::ZonedDateTime;
use std::{collections::HashSet, sync::{Arc, Mutex, MutexGuard, PoisonError}};
use kaleido_application::{CrewNews, Clock, Engine, JournalStore, PresenceKeeper, RunningApps, SettingsStore, SleepGuard};
use kaleido_domain::{AgentAsk, AgentSession, Todo, AppMatch, AppRole, Call, Clip, DayMosaic, Journal, PieceKind, Notice, NoticeKind, AwakeSpan, AwakeState, Command, CountTaste, MediaReading, Meeting, NowPlaying, PillFocus, Settings, TimerState};

uniffi::setup_scaffolding!();

/// Everything the operating system must provide. Each native app implements it.
#[uniffi::export(foreign)]
pub trait SystemHost: Send + Sync {
    /// Prevents sleep, replacing any previous hold.
    fn hold_awake(&self, keep_display_awake: bool);
    /// Lets the computer sleep again.
    fn release_awake(&self);
    /// Whether simulated input is allowed.
    fn presence_authorized(&self) -> bool;
    /// Time since the last input.
    fn seconds_since_input(&self) -> f64;
    /// Simulates the smallest possible input.
    fn nudge(&self);
    /// Identifiers of open applications.
    fn running_app_ids(&self) -> Vec<String>;
    /// Settings saved earlier, as JSON.
    fn load_settings(&self) -> Option<String>;
    /// Persists settings as JSON.
    fn save_settings(&self, json: String);
    /// What got done, saved earlier as JSON.
    fn load_journal(&self) -> Option<String>;
    /// Persists what got done as JSON.
    fn save_journal(&self, json: String);
}

struct HostPorts(Arc<dyn SystemHost>);

impl Clock for HostPorts {
    fn now(&self) -> ZonedDateTime {
        ZonedDateTime::now()
    }
}

impl SleepGuard for HostPorts {
    fn hold(&self, keep_display_awake: bool) {
        self.0.hold_awake(keep_display_awake);
    }
    fn release(&self) {
        self.0.release_awake();
    }
}

impl PresenceKeeper for HostPorts {
    fn is_authorized(&self) -> bool {
        self.0.presence_authorized()
    }
    fn seconds_since_input(&self) -> f64 {
        self.0.seconds_since_input()
    }
    fn nudge(&self) {
        self.0.nudge();
    }
}

impl RunningApps for HostPorts {
    fn ids(&self) -> HashSet<String> {
        self.0.running_app_ids().into_iter().collect()
    }
}

impl SettingsStore for HostPorts {
    fn load(&self) -> Settings {
        self.0.load_settings().and_then(|json| serde_json::from_str(&json).ok()).unwrap_or_default()
    }
    fn save(&self, settings: &Settings) {
        if let Ok(json) = serde_json::to_string(settings) {
            self.0.save_settings(json);
        }
    }
}

impl JournalStore for HostPorts {
    fn load_journal(&self) -> Journal {
        self.0.load_journal().and_then(|json| serde_json::from_str(&json).ok()).unwrap_or_default()
    }
    fn save_journal(&self, journal: &Journal) {
        if let Ok(json) = serde_json::to_string(journal) {
            self.0.save_journal(json);
        }
    }
}

/// Thread-safe entry point to the shared core.
#[derive(uniffi::Object)]
pub struct KaleidoCore {
    engine: Mutex<Engine<HostPorts>>,
}

#[uniffi::export]
impl KaleidoCore {
    /// Loads settings through `host` and applies them.
    #[uniffi::constructor]
    pub fn new(host: Arc<dyn SystemHost>) -> Self {
        Self { engine: Mutex::new(Engine::new(HostPorts(host))) }
    }

    /// Re-evaluates every rule. Call about once per second.
    pub fn tick(&self) -> AwakeState {
        let mut engine = self.lock();
        engine.tick();
        engine.state().clone()
    }

    /// Starts a manual session and remembers its span.
    pub fn start(&self, span: AwakeSpan) -> AwakeState {
        let mut engine = self.lock();
        engine.start(span);
        engine.state().clone()
    }

    /// Ends the manual session; other rules still apply.
    pub fn stop(&self) -> AwakeState {
        let mut engine = self.lock();
        engine.stop();
        engine.state().clone()
    }

    /// Moves the end of a timed session later.
    pub fn extend(&self) -> AwakeState {
        let mut engine = self.lock();
        engine.extend();
        engine.state().clone()
    }

    /// Ends the manual session, or repeats the last one.
    pub fn toggle(&self) -> AwakeState {
        let mut engine = self.lock();
        engine.toggle();
        engine.state().clone()
    }

    /// Current preferences.
    pub fn settings(&self) -> Settings {
        self.lock().settings().clone()
    }

    /// Saves preferences and applies them at once.
    pub fn update_settings(&self, settings: Settings) -> AwakeState {
        let mut engine = self.lock();
        engine.update_settings(settings);
        engine.state().clone()
    }

    /// Understands a sentence without executing it.
    pub fn interpret(&self, input: String) -> Command {
        self.lock().interpret(&input)
    }

    /// Picks what the collapsed pill shows.
    pub fn focus(&self) -> PillFocus {
        self.lock().focus()
    }

    /// Stores what the system says is playing and returns the clean version.
    pub fn record_media(&self, reading: Option<MediaReading>) -> Option<NowPlaying> {
        self.lock().record_media(reading).cloned()
    }

    /// Replaces the known calendar events.
    pub fn set_meetings(&self, meetings: Vec<Meeting>) {
        self.lock().set_meetings(meetings);
    }

    /// The next timed event, including one that began moments ago.
    pub fn next_meeting(&self) -> Option<Meeting> {
        self.lock().next_meeting().cloned()
    }

    /// Events of today that have not ended.
    pub fn remaining_meetings(&self) -> Vec<Meeting> {
        self.lock().remaining_meetings().into_iter().cloned().collect()
    }

    /// Keeps news until the user dismisses it.
    pub fn post_notice(&self, kind: NoticeKind, source: String, subject: String, detail: String) {
        self.lock().post_notice(kind, source, subject, detail);
    }

    /// News not dismissed yet, newest first.
    pub fn notices(&self) -> Vec<Notice> {
        self.lock().notices()
    }

    /// Marks all news as seen without removing it.
    pub fn mark_notices_seen(&self) {
        self.lock().mark_notices_seen();
    }

    /// Removes one notice.
    pub fn dismiss_notice(&self, id: u64) {
        self.lock().dismiss_notice(id);
    }

    /// The latest news, for the few seconds the closed island spells it out.
    pub fn flash(&self) -> Option<Notice> {
        self.lock().flash()
    }

    /// Removes all news.
    pub fn clear_notices(&self) {
        self.lock().clear_notices();
    }

    /// Remembers that something got done.
    pub fn record_piece(&self, kind: PieceKind) {
        self.lock().record_piece(kind);
    }

    /// Remembers a completed reminder, which can be brought back for a few seconds.
    pub fn complete_todo(&self, todo: Todo) {
        self.lock().complete_todo(todo);
    }

    /// The reminder that can still be brought back.
    pub fn undoable_todo(&self) -> Option<Todo> {
        self.lock().undoable_todo().cloned()
    }

    /// The reminder is back: it no longer counts as done.
    pub fn undo_todo(&self) {
        self.lock().undo_todo();
    }

    /// Changes the clock time offered as "until", and the session that uses it.
    pub fn set_until(&self, minute: u16) {
        self.lock().set_until(minute);
    }

    /// Whether the chat of the stream is on screen.
    pub fn is_chat_open(&self) -> bool {
        self.lock().is_chat_open()
    }

    /// Shows or hides the chat. False when it cannot be shown because no channel is known.
    pub fn show_chat(&self, on: bool) -> bool {
        self.lock().show_chat(on)
    }

    /// Opens the chat when the stream starts, and closes it at the end if nobody else opened it.
    pub fn follow_stream(&self, is_live: bool) {
        self.lock().follow_stream(is_live);
    }

    /// What got done this week, Monday first.
    pub fn week(&self) -> Vec<DayMosaic> {
        self.lock().week()
    }

    /// True once a day, when the user is at the computer and wants a brief.
    pub fn take_brief(&self) -> bool {
        self.lock().take_brief()
    }

    /// What to say out loud about an answer, piece by piece; nothing when silence is better.
    /// `asked_aloud` means that the user asked to hear all of it.
    pub fn spoken(&self, text: String, asked_by_voice: bool, asked_aloud: bool, is_muted: bool) -> Vec<String> {
        self.lock().spoken(&text, asked_by_voice, asked_aloud, is_muted)
    }

    /// Remembers a copied text, if the user wants that.
    pub fn record_clip(&self, text: String, is_secret: bool) {
        self.lock().record_clip(text, is_secret);
    }

    /// Copied texts, newest first.
    pub fn clips(&self) -> Vec<Clip> {
        self.lock().clips().to_vec()
    }

    /// Forgets one copied text.
    pub fn forget_clip(&self, id: u64) {
        self.lock().forget_clip(id);
    }

    /// Forgets every copied text.
    pub fn clear_clips(&self) {
        self.lock().clear_clips();
    }

    /// Stores the call the user is in; none outside a call.
    pub fn record_call(&self, call: Option<Call>) {
        self.lock().record_call(call);
    }

    /// Tells whether a file is being downloaded.
    pub fn set_downloading(&self, downloading: bool) {
        self.lock().set_downloading(downloading);
    }

    /// Stores whether the screen is being recorded or shown live.
    pub fn set_on_air(&self, on_air: bool) {
        self.lock().set_on_air(on_air);
    }

    /// Current countdown.
    pub fn timer(&self) -> TimerState {
        self.lock().timer()
    }

    /// Starts a countdown, replacing any other.
    pub fn start_timer(&self, minutes: u32) {
        self.lock().start_timer(minutes);
    }

    /// Pauses or resumes the countdown.
    pub fn toggle_timer(&self) {
        self.lock().toggle_timer();
    }

    /// Cancels the countdown.
    pub fn stop_timer(&self) {
        self.lock().stop_timer();
    }

    /// True once, when the timer runs out.
    pub fn take_finished_timer(&self) -> bool {
        self.lock().take_finished_timer()
    }

    /// Follows the coding agents: keeps their news and tells the island what to do.
    pub fn follow_agents(&self, sessions: Vec<AgentSession>, asks: Vec<AgentAsk>) -> Vec<CrewNews> {
        self.lock().follow_agents(&sessions, &asks)
    }

    /// The user sent a session back to its terminal, so its next status is not news.
    pub fn hand_over_agent(&self, session: String) {
        self.lock().hand_over_agent(session);
    }
}

impl KaleidoCore {
    fn lock(&self) -> MutexGuard<'_, Engine<HostPorts>> {
        self.engine.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// True for commands that write to the user's data.
#[uniffi::export]
pub fn command_needs_confirmation(command: Command) -> bool {
    command.needs_confirmation()
}

/// Position in seconds at a Unix time, without asking the player.
#[uniffi::export]
pub fn media_position(media: NowPlaying, unix_seconds: f64) -> f64 {
    media.position_at(unix_seconds)
}

#[uniffi::remote(Record)]
pub struct CountTaste {
    pub numbers: Vec<u32>,
    pub seconds: u32,
}

/// What to say instead of a count nobody would sit through. None when it can be said whole.
#[uniffi::export]
pub fn count_taste(from: u32, to: u32) -> Option<CountTaste> {
    kaleido_domain::count_taste(from, to)
}

/// Days of events to read, today included.
#[uniffi::export]
pub fn event_days() -> u32 {
    kaleido_domain::EVENT_DAYS
}

/// Days of reminders to read, today included. Overdue ones always count.
#[uniffi::export]
pub fn todo_days() -> u32 {
    kaleido_domain::TODO_DAYS
}

/// Address of the public picture of a YouTube video. None for any other page.
#[uniffi::export]
pub fn video_thumbnail(address: &str) -> Option<String> {
    kaleido_domain::video_thumbnail(address)
}

/// First video-call link among an event's free-form fields.
#[uniffi::export]
pub fn find_call_link(fields: Vec<String>) -> Option<String> {
    kaleido_domain::find_call_link(&fields)
}

/// Finds an app among the installed ones. Each app comes with every name it goes by.
#[uniffi::export]
pub fn match_app(wanted: String, role: Option<AppRole>, apps: Vec<Vec<String>>) -> AppMatch {
    kaleido_domain::match_app(&wanted, role, &apps)
}

/// Name to show for a file a browser is still writing. None when it has none yet.
#[uniffi::export]
pub fn download_name(file: &str) -> Option<String> {
    kaleido_domain::download_name(file).map(Into::into)
}

/// How much of everything is done, from 0 to 1. None when no size is known.
#[uniffi::export]
pub fn overall_progress(fractions: Vec<Option<f64>>) -> Option<f64> {
    kaleido_domain::overall_progress(&fractions)
}

/// Picks the most relevant media when more than one app reports playback.
#[uniffi::export]
pub fn pick_media(readings: Vec<MediaReading>) -> Option<NowPlaying> {
    kaleido_domain::pick_media(readings)
}

/// Lengths of an awake session offered to the user.
#[uniffi::export]
pub fn awake_spans(settings: Settings) -> Vec<AwakeSpan> {
    settings.spans()
}
