//! Time, priority and session rules.
use jiff::{ToSpan, ZonedDateTime, civil::date, tz::TimeZone};
use kaleido_domain::{AgentBoard, AgentChange, AgentEvent, AgentKind, AgentStatus, TimerState, AwakeSpan, PillFocus, PillInputs, WorkHours, pill_focus};

fn zoned(day: i8, hour: i8) -> ZonedDateTime {
    date(2026, 12, day).at(hour, 0, 0, 0).to_zoned_datetime(TimeZone::get("America/Mexico_City").unwrap()).unwrap()
}

#[test]
fn overnight_shift_belongs_to_the_day_it_starts() {
    let shift = WorkHours { weekdays: vec![5], start_minute: 22 * 60, end_minute: 6 * 60 };
    assert!(shift.contains(&zoned(25, 23)));
    assert!(shift.contains(&zoned(26, 3)));
    assert!(!shift.contains(&zoned(25, 3)));
}

#[test]
fn until_a_past_time_means_tomorrow() {
    let now = zoned(25, 15);
    assert_eq!(AwakeSpan::UntilMinute(14 * 60).deadline(&now), Some(zoned(26, 14).timestamp()));
    assert_eq!(AwakeSpan::UntilMinute(18 * 60).deadline(&now), Some(zoned(25, 18).timestamp()));
}

#[test]
fn a_near_meeting_beats_music() {
    let now = zoned(25, 15).timestamp();
    let inputs = |minutes: i64| PillInputs { next_event_start: Some(now + minutes.minutes()), music_playing: true, awake: true, ..PillInputs::default() };
    assert_eq!(pill_focus(inputs(10), now), PillFocus::Meeting);
    assert_eq!(pill_focus(inputs(60), now), PillFocus::Music);
    assert_eq!(pill_focus(PillInputs::default(), now), PillFocus::Idle);
}

#[test]
fn a_blocked_agent_beats_everything() {
    let now = zoned(25, 15).timestamp();
    let inputs = PillInputs { next_event_start: Some(now), agent_needs_you: true, ..PillInputs::default() };
    assert_eq!(pill_focus(inputs, now), PillFocus::AgentNeedsYou);
}

#[test]
fn a_paused_timer_keeps_its_remaining_time() {
    let start = zoned(25, 15).timestamp();
    let paused = TimerState::start(10, start).pause(start + 4.minutes());
    assert_eq!(paused, TimerState::Paused { left_seconds: 360, total_seconds: 600 });
    let resumed = paused.resume(start + 60.minutes());
    assert!(!resumed.is_due(start + 65.minutes()));
    assert!(resumed.is_due(start + 66.minutes()));
}

#[test]
fn the_board_puts_blocked_agents_first_and_forgets_dead_ones() {
    let now = zoned(25, 15).timestamp();
    let event = |id: &str, change| AgentEvent { session_id: id.into(), kind: AgentKind::Codex, project: "app".into(), title: String::new(), change };
    let mut board = AgentBoard::default();
    board.apply(event("a", AgentChange::Working { detail: "npm test".into() }), now);
    board.apply(event("b", AgentChange::NeedsYou { detail: "rm".into() }), now);
    assert_eq!(board.sessions()[0].status, AgentStatus::NeedsYou);
    board.apply(event("b", AgentChange::Ended), now);
    board.forget_stale(now + 4.hours());
    assert!(board.sessions().is_empty());
}

#[test]
fn a_download_goes_before_music_but_after_what_needs_attention() {
    let now = zoned(25, 15).timestamp();
    let inputs = PillInputs { downloading: true, music_playing: true, agents_working: true, ..PillInputs::default() };
    assert_eq!(pill_focus(inputs, now), PillFocus::Downloading);
    assert_eq!(pill_focus(PillInputs { timer_on: true, ..inputs }, now), PillFocus::Timer);
    assert_eq!(pill_focus(PillInputs { in_call: true, ..inputs }, now), PillFocus::Call);
}
