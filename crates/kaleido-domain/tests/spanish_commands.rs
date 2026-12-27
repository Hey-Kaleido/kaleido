//! Spanish sentences and the commands they must produce.
use jiff::{Timestamp, ZonedDateTime, civil::date, tz::TimeZone};
use kaleido_domain::{AwakeSpan, Command, MissingDetail, MusicAction, When, interpret};

/// Friday 25 December 2026, 15:00 in Mexico City.
fn now() -> ZonedDateTime {
    date(2026, 12, 25).at(15, 0, 0, 0).to_zoned_datetime(tz()).unwrap()
}

fn tz() -> TimeZone {
    TimeZone::get("America/Mexico_City").unwrap()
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
    reminder("Recuérdame mañana a las 9 pagar la luz", "Pagar la luz", Some((at(12, 26, 9, 0), true)));
    reminder("recuérdame pagar la luz mañana a las 9 de la noche", "Pagar la luz", Some((at(12, 26, 21, 0), true)));
    reminder("recuérdame en media hora sacar la ropa", "Sacar la ropa", Some((at(12, 25, 15, 30), true)));
    reminder("avísame en 2 horas y media que salga el pastel", "Salga el pastel", Some((at(12, 25, 17, 30), true)));
    reminder("recuérdame comprar leche", "Comprar leche", None);
    reminder("recuérdame el lunes llamar al banco", "Llamar al banco", Some((at(12, 28, 9, 0), false)));
    reminder("recuérdame llamar a mi mamá a las 4", "Llamar a mi mamá", Some((at(12, 25, 16, 0), true)));
    reminder("recuérdame a las 2 tomar agua", "Tomar agua", Some((at(12, 26, 14, 0), true)));
    reminder("recuérdame el 5 de enero renovar el seguro", "Renovar el seguro", Some((at(1, 5, 9, 0), false)));
    reminder("recuérdame mañana en la mañana ir al súper", "Ir al súper", Some((at(12, 26, 9, 0), true)));
    reminder("recuérdame mañana a las 7:30 pm la cena", "La cena", Some((at(12, 26, 19, 30), true)));
    reminder("recuérdame preparar la junta mañana", "Preparar la junta", Some((at(12, 26, 9, 0), false)));
}

#[test]
fn events() {
    event("Agenda junta con Ana el lunes a las 4 por media hora", "Junta con Ana", at(12, 28, 16, 0), at(12, 28, 16, 30));
    event("agenda una cita con el dentista mañana a las 10 y media", "Cita con el dentista", at(12, 26, 10, 30), at(12, 26, 11, 30));
    event("ponme una llamada con Luis hoy a las 5 menos cuarto", "Llamada con Luis", at(12, 25, 16, 45), at(12, 25, 17, 45));
}

#[test]
fn missing_details_are_asked_for() {
    assert_eq!(interpret("agenda junta con Ana el lunes", &now()), Command::Incomplete { missing: MissingDetail::Time });
    assert_eq!(interpret("recuérdame mañana a las 9", &now()), Command::Incomplete { missing: MissingDetail::Title });
}

#[test]
fn awake() {
    let start = |input: &str| match interpret(input, &now()) {
        Command::StartAwake { span } => span,
        other => panic!("{input}: {other:?}"),
    };
    assert_eq!(start("mantén la mac despierta"), AwakeSpan::Indefinite);
    assert_eq!(start("no te duermas por 2 horas"), AwakeSpan::Minutes(120));
    assert_eq!(start("quédate despierta hasta las 6"), AwakeSpan::UntilMinute(18 * 60));
    assert_eq!(interpret("ya duérmete", &now()), Command::StopAwake);
}

#[test]
fn timers() {
    assert_eq!(interpret("pon un temporizador de 10 minutos", &now()), Command::StartTimer { minutes: 10 });
    assert_eq!(interpret("temporizador para la pasta de media hora", &now()), Command::StartTimer { minutes: 30 });
    assert_eq!(interpret("inicia un pomodoro", &now()), Command::StartTimer { minutes: 25 });
    assert_eq!(interpret("cancela el temporizador", &now()), Command::StopTimer);
}

#[test]
fn music_and_day() {
    assert_eq!(interpret("pausa", &now()), Command::Music { action: MusicAction::Pause, service: None });
    assert_eq!(interpret("pon música", &now()), Command::Music { action: MusicAction::Play, service: None });
    assert_eq!(interpret("siguiente canción", &now()), Command::Music { action: MusicAction::Next, service: None });
    assert_eq!(interpret("¿Qué tengo hoy?", &now()), Command::ShowDay);
}

#[test]
fn nonsense_never_becomes_an_action() {
    for input in ["", "   ", "hola", "cuéntame un chiste", "a las", "el", "en", "¿?"] {
        assert_eq!(interpret(input, &now()), Command::Unknown, "{input:?}");
    }
}

#[test]
fn only_writes_need_confirmation() {
    assert!(interpret("recuérdame comprar leche", &now()).needs_confirmation());
    assert!(!interpret("pausa", &now()).needs_confirmation());
}
