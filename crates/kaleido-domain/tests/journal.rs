//! Pieces earned during the week and the daily brief.
use jiff::{ToSpan, ZonedDateTime, civil::date, tz::TimeZone};
use kaleido_domain::{Journal, PieceKind};

/// Wednesday 23 December 2026, 9:00.
fn morning() -> ZonedDateTime {
    date(2026, 12, 23).at(9, 0, 0, 0).to_zoned_datetime(TimeZone::get("America/Mexico_City").unwrap()).unwrap()
}

#[test]
fn a_week_starts_on_monday_and_keeps_each_day_apart() {
    let mut journal = Journal::default();
    let now = morning();
    journal.record(PieceKind::Todo, &now.checked_sub(1.day()).unwrap());
    journal.record(PieceKind::Focus, &now);
    journal.record(PieceKind::Agent, &now);
    let week = journal.week(&now);
    let counts: Vec<_> = week.iter().map(|day| day.pieces.len()).collect();
    assert_eq!(counts, [0, 1, 2, 0, 0, 0, 0]);
    assert!(week[2].is_today && !week[2].is_ahead && week[3].is_ahead);
}

#[test]
fn late_evening_belongs_to_the_local_day() {
    let mut journal = Journal::default();
    let late = morning().checked_add(14.hours().minutes(30)).unwrap();
    journal.record(PieceKind::Todo, &late);
    assert_eq!(journal.week(&late)[2].pieces, [PieceKind::Todo]);
}

#[test]
fn undo_takes_back_only_todays_latest_of_that_kind() {
    let mut journal = Journal::default();
    let now = morning();
    journal.record(PieceKind::Todo, &now.checked_sub(1.day()).unwrap());
    journal.record(PieceKind::Focus, &now);
    journal.undo(PieceKind::Todo, &now);
    let week = journal.week(&now);
    assert_eq!((week[1].pieces.len(), week[2].pieces.len()), (1, 1));
}

#[test]
fn a_day_has_a_limit() {
    let mut journal = Journal::default();
    let accepted = (0..100).filter(|_| journal.record(PieceKind::Agent, &morning())).count();
    assert_eq!(accepted, 24);
}

#[test]
fn the_brief_comes_once_a_day_and_never_at_night() {
    let mut journal = Journal::default();
    let now = morning();
    assert!(!journal.take_brief(&now.checked_sub(6.hours()).unwrap()));
    assert!(journal.take_brief(&now));
    assert!(!journal.take_brief(&now.checked_add(2.hours()).unwrap()));
    assert!(journal.take_brief(&now.checked_add(1.day()).unwrap()));
}
