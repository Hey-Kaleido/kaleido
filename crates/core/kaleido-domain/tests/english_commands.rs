//! English sentences and the commands they must produce.
use jiff::{Timestamp, ZonedDateTime, civil::date, tz::TimeZone};
use kaleido_domain::{AwakeSpan, Command, MissingDetail, MusicAction, When, interpret};

/// Friday 25 December 2026, 15:00 in New York.
fn now() -> ZonedDateTime {
    date(2026, 12, 25).at(15, 0, 0, 0).to_zoned_datetime(tz()).unwrap()
}

fn tz() -> TimeZone {
    TimeZone::get("America/New_York").unwrap()
}

fn at(month: i8, day: i8, hour: i8, minute: i8) -> Timestamp {
    let year = if month == 12 { 2026 } else { 2027 };
    date(year, month, day).at(hour, minute, 0, 0).to_zoned_datetime(tz()).unwrap().timestamp()
}

#[track_caller]
fn reminder(input: &str, title: &str, when: Option<(Timestamp, bool)>) {
    let when = when.map(|(at, has_time)| When { at, has_time });
    assert_eq!(interpret(input, &now()), Command::CreateReminder { title: title.into(), when, repeats: None }, "{input}");
}

#[track_caller]
fn event(input: &str, title: &str, start: Timestamp, end: Timestamp) {
    assert_eq!(interpret(input, &now()), Command::CreateEvent { title: title.into(), start, end, repeats: None }, "{input}");
}

#[test]
fn reminders() {
    reminder("Remind me tomorrow at 9 to pay the bill", "Pay the bill", Some((at(12, 26, 9, 0), true)));
    reminder("remind me to call mom at 4", "Call mom", Some((at(12, 25, 16, 0), true)));
    reminder("remind me in half an hour to move the car", "Move the car", Some((at(12, 25, 15, 30), true)));
    reminder("remind me to buy milk", "Buy milk", None);
    reminder("remind me on monday to call the bank", "Call the bank", Some((at(12, 28, 9, 0), false)));
    reminder("remind me on January 5th to renew the insurance", "Renew the insurance", Some((at(1, 5, 9, 0), false)));
    reminder("remind me tomorrow morning to water the plants", "Water the plants", Some((at(12, 26, 9, 0), true)));
    reminder("don't let me forget the keys tonight", "The keys", Some((at(12, 25, 20, 0), true)));
}

#[test]
fn events() {
    event("Schedule a meeting with Ana on Monday at 4 for half an hour", "Meeting with Ana", at(12, 28, 16, 0), at(12, 28, 16, 30));
    event("add lunch with Luis tomorrow at 12:30 pm", "Lunch with Luis", at(12, 26, 12, 30), at(12, 26, 13, 30));
    event("book a call with Sam today at quarter to 5", "Call with Sam", at(12, 25, 16, 45), at(12, 25, 17, 45));
}

#[test]
fn missing_details_are_asked_for() {
    assert_eq!(interpret("schedule a meeting with Ana on Monday", &now()), Command::Incomplete { missing: MissingDetail::Time });
    assert_eq!(interpret("remind me tomorrow at 9", &now()), Command::Incomplete { missing: MissingDetail::Title });
}

#[test]
fn quick_actions() {
    let cases = [
        ("set a timer for 10 minutes", Command::StartTimer { minutes: 10 }),
        ("start a pomodoro", Command::StartTimer { minutes: 25 }),
        ("cancel the timer", Command::StopTimer),
        ("keep my mac awake", Command::StartAwake { span: AwakeSpan::Indefinite }),
        ("stay awake for 2 hours", Command::StartAwake { span: AwakeSpan::Minutes(120) }),
        ("stay awake until 6", Command::StartAwake { span: AwakeSpan::UntilMinute(18 * 60) }),
        ("you can sleep", Command::StopAwake),
        ("pause", Command::Music { action: MusicAction::Pause, service: None }),
        ("play some music", Command::Music { action: MusicAction::Play, service: None }),
        ("next song", Command::Music { action: MusicAction::Next, service: None }),
        ("What do I have today?", Command::ShowDay),
    ];
    for (input, command) in cases {
        assert_eq!(interpret(input, &now()), command, "{input}");
    }
}

#[test]
fn nonsense_never_becomes_an_action() {
    for input in ["hello", "tell me a joke", "at the", "in", "on"] {
        assert_eq!(interpret(input, &now()), Command::Unknown, "{input:?}");
    }
}
