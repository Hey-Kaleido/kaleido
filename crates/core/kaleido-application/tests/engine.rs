//! Awake engine against a simulated computer.
use jiff::{ToSpan, ZonedDateTime, civil::date, tz::TimeZone};
use std::{cell::{Cell, RefCell}, collections::HashSet, rc::Rc};
use kaleido_application::{AssistantEffect, AssistantEvent, Clock, Engine, JournalStore, PresenceKeeper, RunningApps, SettingsStore, SleepGuard};
use kaleido_domain::{AgentKind, AgentSession, AgentStatus, NoticeKind, Todo, Call, Meeting, PillFocus, SpeechSettings, AppRule, AwakeSpan, Journal, PieceKind, Settings};

struct World {
    now: RefCell<ZonedDateTime>,
    log: RefCell<Vec<String>>,
    idle: Cell<f64>,
    authorized: Cell<bool>,
    running: RefCell<HashSet<String>>,
    saved: RefCell<Settings>,
    journal: RefCell<Journal>,
}

#[derive(Clone)]
struct Fake(Rc<World>);

impl Fake {
    fn new(settings: Settings) -> Self {
        let now = date(2026, 12, 25).at(15, 0, 0, 0).to_zoned_datetime(TimeZone::UTC).unwrap();
        Self(Rc::new(World {
            now: RefCell::new(now),
            log: RefCell::default(),
            idle: Cell::new(0.0),
            authorized: Cell::new(true),
            running: RefCell::default(),
            saved: RefCell::new(settings),
            journal: RefCell::default(),
        }))
    }
    fn advance(&self, minutes: i64) {
        let next = self.0.now.borrow().checked_add(minutes.minutes()).unwrap();
        *self.0.now.borrow_mut() = next;
    }
    fn log(&self) -> Vec<String> {
        self.0.log.borrow().clone()
    }
}

impl Clock for Fake {
    fn now(&self) -> ZonedDateTime {
        self.0.now.borrow().clone()
    }
}
impl SleepGuard for Fake {
    fn hold(&self, display: bool) {
        self.0.log.borrow_mut().push(format!("hold display={display}"));
    }
    fn release(&self) {
        self.0.log.borrow_mut().push("release".into());
    }
}
impl PresenceKeeper for Fake {
    fn is_authorized(&self) -> bool {
        self.0.authorized.get()
    }
    fn seconds_since_input(&self) -> f64 {
        self.0.idle.get()
    }
    fn nudge(&self) {
        self.0.log.borrow_mut().push("nudge".into());
    }
}
impl RunningApps for Fake {
    fn ids(&self) -> HashSet<String> {
        self.0.running.borrow().clone()
    }
}
impl SettingsStore for Fake {
    fn load(&self) -> Settings {
        self.0.saved.borrow().clone()
    }
    fn save(&self, settings: &Settings) {
        *self.0.saved.borrow_mut() = settings.clone();
    }
}
impl JournalStore for Fake {
    fn load_journal(&self) -> Journal {
        self.0.journal.borrow().clone()
    }
    fn save_journal(&self, journal: &Journal) {
        *self.0.journal.borrow_mut() = journal.clone();
    }
}

#[test]
fn a_timed_session_holds_once_and_releases_at_its_deadline() {
    let world = Fake::new(Settings::default());
    let mut engine = Engine::new(world.clone());
    engine.start(AwakeSpan::Minutes(30));
    engine.tick();
    world.advance(29);
    engine.tick();
    assert!(engine.state().is_awake());
    world.advance(1);
    engine.tick();
    assert!(!engine.state().is_awake());
    assert_eq!(world.log(), ["hold display=true", "release"]);
}

#[test]
fn presence_nudges_only_when_awake_idle_and_authorized() {
    let world = Fake::new(Settings { presence_enabled: true, presence_idle_seconds: 60, ..Settings::default() });
    let mut engine = Engine::new(world.clone());
    world.0.idle.set(90.0);
    engine.tick();
    assert!(world.log().is_empty());
    engine.start(AwakeSpan::Indefinite);
    world.0.authorized.set(false);
    engine.tick();
    world.0.authorized.set(true);
    engine.tick();
    assert_eq!(world.log(), ["hold display=true", "nudge"]);
}

#[test]
fn an_app_rule_outlives_a_manual_stop() {
    let rule = AppRule { app_id: "us.zoom.xos".into(), name: "Zoom".into() };
    let world = Fake::new(Settings { app_rules_enabled: true, app_rules: vec![rule], ..Settings::default() });
    world.0.running.borrow_mut().insert("us.zoom.xos".into());
    let mut engine = Engine::new(world.clone());
    engine.start(AwakeSpan::Indefinite);
    engine.stop();
    assert!(engine.state().is_awake());
    world.0.running.borrow_mut().clear();
    engine.tick();
    assert!(!engine.state().is_awake());
}

#[test]
fn changing_the_display_option_swaps_the_hold() {
    let world = Fake::new(Settings::default());
    let mut engine = Engine::new(world.clone());
    engine.start(AwakeSpan::Indefinite);
    engine.update_settings(Settings { keep_display_awake: false, ..engine.settings().clone() });
    assert_eq!(world.log(), ["hold display=true", "hold display=false"]);
}

#[test]
fn a_finished_focus_session_is_remembered_after_a_restart() {
    let world = Fake::new(Settings::default());
    let mut engine = Engine::new(world.clone());
    engine.start_timer(25);
    engine.stop_timer();
    engine.start_timer(25);
    world.advance(25);
    assert!(engine.take_finished_timer());
    let restarted = Engine::new(world);
    let today = restarted.week().into_iter().find(|day| day.is_today).unwrap();
    assert_eq!(today.pieces, [PieceKind::Focus]);
}

#[test]
fn the_brief_waits_until_the_user_is_here() {
    let world = Fake::new(Settings::default());
    let mut engine = Engine::new(world.clone());
    world.0.idle.set(300.0);
    assert!(!engine.take_brief());
    world.0.idle.set(1.0);
    assert!(engine.take_brief());
    assert!(!engine.take_brief());
    let mut quiet = Engine::new(Fake::new(Settings { daily_brief: false, ..Settings::default() }));
    assert!(!quiet.take_brief());
}

#[test]
fn a_timed_session_can_be_extended() {
    let fake = Fake::new(Settings { extend_minutes: 15, ..Settings::default() });
    let mut engine = Engine::new(fake.clone());
    engine.start(AwakeSpan::Minutes(30));
    engine.extend();
    fake.advance(44);
    engine.tick();
    assert!(engine.state().is_awake());
    fake.advance(1);
    engine.tick();
    assert!(!engine.state().is_awake());
}

#[test]
fn an_open_session_stays_open_when_extended() {
    let mut engine = Engine::new(Fake::new(Settings::default()));
    engine.start(AwakeSpan::Indefinite);
    engine.extend();
    assert_eq!(engine.state().reasons, [kaleido_domain::AwakeReason::Manual { until: None }]);
}

#[test]
fn answers_are_silent_in_meetings_and_calls() {
    let fake = Fake::new(Settings { speech: SpeechSettings { enabled: true, ..Default::default() }, ..Settings::default() });
    let mut engine = Engine::new(fake.clone());
    assert_eq!(engine.spoken("Hi.", true, false, false), ["Hi."]);
    engine.record_call(Some(Call::default()));
    assert_eq!((engine.spoken("Hi.", true, true, false), engine.focus()), (vec![], PillFocus::Call));
    engine.record_call(None);
    let start = fake.now().timestamp();
    let end = start.checked_add(30.minutes()).unwrap();
    engine.set_meetings(vec![Meeting { id: "1".into(), title: "Demo".into(), start, end, is_all_day: false, join_url: None }]);
    assert!(engine.spoken("Hi.", true, false, false).is_empty());
    fake.advance(30);
    assert!(!engine.spoken("Hi.", true, false, false).is_empty());
}

#[test]
fn copied_texts_are_kept_only_while_the_user_wants() {
    let mut engine = Engine::new(Fake::new(Settings::default()));
    engine.record_clip("one".into(), false);
    assert!(engine.clips().is_empty());
    engine.update_settings(Settings { keeps_clips: true, ..Settings::default() });
    engine.record_clip("two".into(), false);
    assert_eq!(engine.clips().len(), 1);
    engine.update_settings(Settings::default());
    assert!(engine.clips().is_empty());
}

#[test]
fn the_engine_carries_out_what_it_owns() {
    let mut engine = Engine::new(Fake::new(Settings::default()));
    let mut ask = |text: &str| engine.assist(AssistantEvent::Submitted { text: text.into(), by_voice: true, mind: Default::default() });
    assert_eq!(ask("set a timer for 5 minutes"), [AssistantEffect::Hush, AssistantEffect::Refresh, AssistantEffect::SayFeedback, AssistantEffect::ClearInput]);
    assert!(matches!(ask("take a screenshot")[..], [AssistantEffect::Hush, AssistantEffect::Perform { .. }]));
    assert_ne!(engine.timer(), kaleido_domain::TimerState::Off);
    assert!(engine.assistant().is_working);
}

fn session(status: AgentStatus) -> AgentSession {
    let updated_at = date(2026, 12, 25).at(15, 0, 0, 0).to_zoned_datetime(TimeZone::UTC).unwrap().timestamp();
    AgentSession { id: "s1".into(), kind: AgentKind::Codex, project: "shop".into(), title: String::new(), status, detail: "tests".into(), updated_at }
}

#[test]
fn agents_leave_news_only_when_their_status_changes() {
    let fake = Fake::new(Settings::default());
    let mut engine = Engine::new(fake.clone());
    assert!(engine.follow_agents(&[session(AgentStatus::Finished)], &[]).is_empty() && engine.notices().is_empty());
    engine.follow_agents(&[session(AgentStatus::Working)], &[]);
    assert!(engine.state().is_awake() && engine.focus() == PillFocus::AgentsWorking);
    engine.follow_agents(&[session(AgentStatus::Finished)], &[]);
    let flash = engine.flash().unwrap();
    assert_eq!((flash.kind, flash.subject.as_str()), (NoticeKind::AgentFinished, "shop"));
    fake.advance(1);
    assert!(engine.flash().is_none() && engine.notices().len() == 1);
    // The user chose the terminal, so it is not news.
    engine.hand_over_agent("s1".into());
    engine.follow_agents(&[session(AgentStatus::InTerminal)], &[]);
    assert_eq!(engine.notices()[0].kind, NoticeKind::AgentFinished);
}

#[test]
fn going_back_to_an_agent_turns_its_news_off_without_removing_it() {
    let mut engine = Engine::new(Fake::new(Settings::default()));
    engine.follow_agents(&[session(AgentStatus::Working)], &[]);
    engine.follow_agents(&[session(AgentStatus::Finished)], &[]);
    assert!(engine.flash().is_some() && !engine.notices()[0].is_seen);
    engine.follow_agents(&[session(AgentStatus::Working)], &[]);
    assert!(engine.flash().is_none() && engine.notices()[0].is_seen);
}

#[test]
fn a_completed_reminder_can_come_back_for_a_moment() {
    let fake = Fake::new(Settings::default());
    let mut engine = Engine::new(fake.clone());
    let done = |engine: &Engine<Fake>| engine.week().iter().map(|day| day.pieces.len()).sum::<usize>();
    let todo = Todo { id: "1".into(), title: "Milk".into(), due: None, has_time: false };
    engine.complete_todo(todo.clone());
    assert_eq!((engine.undoable_todo(), done(&engine)), (Some(&todo), 1));
    engine.undo_todo();
    assert_eq!((engine.undoable_todo(), done(&engine)), (None, 0));
    engine.complete_todo(todo);
    fake.advance(1);
    assert!(engine.undoable_todo().is_none());
}

#[test]
fn a_stream_closes_only_the_chat_it_opened() {
    let mut engine = Engine::new(Fake::new(Settings::default()));
    engine.follow_stream(true);
    assert!(!engine.is_chat_open() && !engine.show_chat(true));
    engine.update_settings(Settings { chat_channel: "ana".into(), ..Settings::default() });
    assert!(engine.is_chat_open());
    engine.follow_stream(false);
    assert!(engine.is_chat_open());
    engine.show_chat(false);
    engine.follow_stream(true);
    assert!(engine.is_chat_open());
    engine.follow_stream(false);
    assert!(!engine.is_chat_open());
    assert!(engine.show_chat(true));
    engine.follow_stream(true);
    engine.follow_stream(false);
    assert!(engine.is_chat_open());
}
