//! Habits: reminders and events that come back.
use jiff::{ZonedDateTime, civil::date, tz::TimeZone};
use kaleido_domain::{Command, Repeat, interpret};

/// Friday 25 December 2026, 15:00.
fn now() -> ZonedDateTime {
    date(2026, 12, 25).at(15, 0, 0, 0).to_zoned_datetime(TimeZone::UTC).unwrap()
}

fn on(days: &[u8]) -> Repeat {
    Repeat::Days { days: days.into() }
}

#[track_caller]
fn check(input: &str, title: &str, first: &str, repeats: Repeat) {
    let (said, at, again) = match interpret(input, &now()) {
        Command::CreateReminder { title, when: Some(when), repeats } => (title, when.at, repeats),
        Command::CreateEvent { title, start, repeats, .. } => (title, start, repeats),
        other => panic!("{input}: {other:?}"),
    };
    assert_eq!((said.as_str(), at.to_string().as_str(), again), (title, first, Some(repeats)), "{input}");
}

#[test]
fn a_day_can_come_back() {
    check("recuérdame tomar agua cada día a las 9", "Tomar agua", "2026-12-26T09:00:00Z", Repeat::Daily);
    check("remind me to stretch every day at 5 pm", "Stretch", "2026-12-25T17:00:00Z", Repeat::Daily);
    check("recuérdame todas las noches lavarme los dientes", "Lavarme los dientes", "2026-12-25T20:00:00Z", Repeat::Daily);
    check("rappelle-moi de prendre mes vitamines tous les matins", "Prendre mes vitamines", "2026-12-26T09:00:00Z", Repeat::Daily);
    check("me lembre de beber água todos os dias às 10", "Beber água", "2026-12-26T10:00:00Z", Repeat::Daily);
}

#[test]
fn without_an_hour_it_starts_today() {
    check("recuérdame meditar todos los días", "Meditar", "2026-12-25T09:00:00Z", Repeat::Daily);
}

#[test]
fn weekdays_skip_the_weekend() {
    check("recuérdame mandar el reporte de lunes a viernes a las 9", "Mandar el reporte", "2026-12-28T09:00:00Z", on(&[1, 2, 3, 4, 5]));
    check("remind me to check the mail every weekday at 9 am", "Check the mail", "2026-12-28T09:00:00Z", on(&[1, 2, 3, 4, 5]));
}

#[test]
fn a_day_of_the_week_can_come_back() {
    check("remind me to water the plants every monday at 8", "Water the plants", "2026-12-28T08:00:00Z", Repeat::Weekly);
    check("remind me to water the plants on mondays", "Water the plants", "2026-12-28T09:00:00Z", Repeat::Weekly);
    check("recuérdame ir al gym todos los lunes", "Ir al gym", "2026-12-28T09:00:00Z", Repeat::Weekly);
    check("agenda junta con Ana los martes a las 4", "Junta con Ana", "2026-12-29T16:00:00Z", Repeat::Weekly);
    check("rappelle-moi de sortir les poubelles tous les mardis à 20h", "Sortir les poubelles", "2026-12-29T20:00:00Z", Repeat::Weekly);
    check("me lembre de regar as plantas toda segunda às 8", "Regar as plantas", "2026-12-28T08:00:00Z", Repeat::Weekly);
}

#[test]
fn several_days_can_come_back() {
    check("recuérdame ir al gym cada lunes y miércoles a las 7 pm", "Ir al gym", "2026-12-28T19:00:00Z", on(&[1, 3]));
    check("remind me to run on mondays, wednesdays and fridays at 5 pm", "Run", "2026-12-25T17:00:00Z", on(&[1, 3, 5]));
    check("remind me to run every monday and every friday at 9 am", "Run", "2026-12-28T09:00:00Z", on(&[1, 5]));
    check("rappelle-moi de courir tous les mardis et jeudis à 20h", "Courir", "2026-12-29T20:00:00Z", on(&[2, 4]));
    check("me lembre de correr às terças e quintas às 8", "Correr", "2026-12-29T08:00:00Z", on(&[2, 4]));
}

#[test]
fn today_counts_unless_its_hour_is_gone() {
    check("remind me to call mom every friday at 8 pm", "Call mom", "2026-12-25T20:00:00Z", Repeat::Weekly);
    check("remind me to call mom every friday at 9 am", "Call mom", "2027-01-01T09:00:00Z", Repeat::Weekly);
}

#[test]
fn a_month_can_come_back() {
    check("recuérdame pagar la renta cada mes el día 5", "Pagar la renta", "2027-01-05T09:00:00Z", Repeat::Monthly);
    check("remind me to pay the rent every month on the 5th", "Pay the rent", "2027-01-05T09:00:00Z", Repeat::Monthly);
}

#[test]
fn once_is_once() {
    for input in ["recuérdame mañana llamar a Ana", "remind me to call Ana on monday at 9 am", "remind me to send the daily report", "recuérdame comprar el diario"] {
        assert!(matches!(interpret(input, &now()), Command::CreateReminder { repeats: None, .. }), "{input}");
    }
}
