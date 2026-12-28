//! What a model chooses becomes a command only through the catalog, and the calendar is worked out here.
use jiff::{ZonedDateTime, civil::date, tz::TimeZone};
use kaleido_domain::{Accepts, AwakeSpan, Command, MissingDetail, AnswerShape, Step, SystemTool, Verdict, catalog::{self, TOOLS}, reason};

/// A Friday at three in the afternoon.
fn now() -> ZonedDateTime {
    date(2026, 12, 25).at(15, 0, 0, 0).to_zoned_datetime(TimeZone::UTC).unwrap()
}

fn command(tool: &str, request: &str, values: &[&str]) -> Option<Command> {
    let values: Vec<_> = values.iter().map(|value| (*value).to_owned()).collect();
    reason::command(catalog::find(tool).unwrap(), &values, request, &now())
}

fn rows(tools: &[&str]) -> Vec<Vec<String>> {
    tools.iter().map(|tool| vec!["something happens".into(), (*tool).into()]).collect()
}

#[test]
fn the_model_reasons_before_it_chooses_and_words_are_always_an_option() {
    let form = reason::plan_form("hola");
    assert_eq!((form.question.as_str(), form.fields[0].accepts.clone()), ("hola", Accepts::Words));
    let Accepts::OneOf { options } = &form.fields[1].accepts else { panic!("no list") };
    assert_eq!((options[0].as_str(), options.len()), ("talk", TOOLS.len() + 4));
    assert!(TOOLS.iter().all(|tool| form.instructions.contains(&format!("\n{}: {}\n", tool.id, tool.purpose))));
}

#[test]
fn the_rules_never_depend_on_the_request() {
    assert_eq!(reason::plan_form("hola").instructions, reason::plan_form("pon jazz").instructions);
}

#[test]
fn every_example_of_the_rules_uses_a_real_tool() {
    let rules = reason::plan_form("").instructions;
    let chosen: Vec<_> = rules.lines().filter_map(|line| line.split_once("\" -> ")).flat_map(|(_, plan)| plan.split(']')).filter_map(|step| step.rsplit_once(": ")).collect();
    assert!(chosen.len() > 10);
    assert!(chosen.iter().all(|(_, tool)| ["talk", "show_steps", "show_list", "show_comparison"].contains(tool) || catalog::find(tool).is_some()), "{chosen:?}");
}

#[test]
fn a_plan_is_read_only_when_every_tool_exists() {
    let ids = |tools: &[&str]| reason::intents(&rows(tools)).map(|intents| intents.iter().map(|intent| intent.tool.id).collect::<Vec<_>>());
    assert_eq!(ids(&["talk"]), Some(vec![]));
    assert_eq!(ids(&["open_app", "talk", "set_volume"]), Some(vec!["open_app", "set_volume"]));
    assert_eq!(ids(&["show_steps"]), Some(vec![]));
    assert_eq!(reason::shape(&rows(&["show_steps"])), AnswerShape::Steps);
    assert_eq!(ids(&["erase_disk"]), None);
    assert_eq!(ids(&[]), None);
}

/// When an event starts: the words that say it, the day, the minutes to wait, the month and the hour.
fn start(words: &str, day: &str, wait: &str, month: &str, hour: &str) -> String {
    let values = ["cita", words, day, wait, "1", month, hour, "none", "none", "never"];
    match command("create_event", &format!("cita {words}"), &values) {
        Some(Command::CreateEvent { start, .. }) => start.to_string(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn moments_are_worked_out_from_the_day_and_hour() {
    let at = |words: &str, day: &str, hour: &str| start(words, day, "none", "none", hour);
    assert_eq!(at("el martes a las 10", "tuesday", "10:00"), "2026-12-29T10:00:00Z");
    assert_eq!(at("el viernes a las 6 pm", "friday", "18:00"), "2026-12-25T18:00:00Z");
    assert_eq!(at("el viernes a las 10", "friday", "10:00"), "2027-01-01T10:00:00Z");
    assert_eq!(at("mañana a las 9:30", "tomorrow", "09:30"), "2026-12-26T09:30:00Z");
    // Without a day, or when today is over, it is the next time the clock says so.
    assert_eq!(at("a las 8", "none", "08:00"), "2026-12-25T20:00:00Z");
    assert_eq!(at("hoy a las 8", "today", "8"), "2026-12-25T20:00:00Z");
    assert_eq!(at("a las 2", "none", "02:00"), "2026-12-26T02:00:00Z");
    assert_eq!(start("en una hora", "minutes_from_now", "60", "none", "none"), "2026-12-25T16:00:00Z");
}

#[test]
fn the_day_of_a_month_is_the_number_the_user_said() {
    // The model chose another day and another number.
    assert_eq!(start("el 5 a las 4 de la tarde", "friday", "none", "none", "16:00"), "2027-01-05T16:00:00Z");
    assert_eq!(start("14 de febrero a las 11", "today", "none", "february", "11"), "2027-02-14T11:00:00Z");
}

#[test]
fn what_the_user_did_not_say_is_not_used() {
    let reminder = |values: [&str; 6]| match command("create_reminder", "recuérdame comprar pan mañana", &[&["comprar pan"], &values[..], &["never"]].concat()) {
        Some(Command::CreateReminder { when, .. }) => when,
        other => panic!("{other:?}"),
    };
    assert_eq!(reminder(["next friday", "friday", "none", "1", "none", "09:00"]), None);
    assert!(!reminder(["mañana", "tomorrow", "0", "1", "none", "00:00"]).unwrap().has_time);
    assert_eq!(command("open_website", "métete a la página del banco", &["example.com", "any"]), None);
    assert!(command("open_website", "entra a example.com", &["example.com", "any"]).is_some());
}

#[test]
fn what_is_missing_is_asked_for() {
    let event = |title: &str, hour: &str| command("create_event", "junta con Ana a las 10", &[title, "a las 10", "none", "none", "1", "none", hour, "none", "none", "never"]);
    assert_eq!(event("junta con Ana", "none"), Some(Command::Incomplete { missing: MissingDetail::Time }));
    assert_eq!(event("none", "10:00"), Some(Command::Incomplete { missing: MissingDetail::Title }));
}

#[test]
fn values_keep_the_words_of_the_user() {
    let play = |request: &str, what: &str| match command("play_music", request, &[what, "any"]) {
        Some(Command::PlayMusic { query, .. }) => query,
        other => panic!("{other:?}"),
    };
    assert_eq!(play("ponme a José José", "Jose Jose"), "José José");
    // What the model worked out by itself is still a value.
    assert_eq!(play("algo para correr", "workout mix"), "workout mix");
    let note = command("create_note", "escribe que debo 200 a Memo", &["debo 200 a Memo"]);
    assert_eq!(note, Some(Command::System { tool: SystemTool::CreateNote { text: "Debo 200 a Memo".into() } }));
}

#[test]
fn a_length_is_not_an_hour_of_the_clock() {
    let awake = |request: &str, minutes: [&str; 2], until: [&str; 2]| command("keep_awake", request, &[minutes, until].concat());
    let span = |span| Some(Command::StartAwake { span });
    assert_eq!(awake("que no se duerma", ["none", "none"], ["none", "none"]), span(AwakeSpan::Indefinite));
    assert_eq!(awake("prendida dos horas", ["dos horas", "120"], ["dos horas", "02:00"]), span(AwakeSpan::Minutes(120)));
    assert_eq!(awake("prendida hasta las 6", ["prendida", "120"], ["hasta las 6", "18:00"]), span(AwakeSpan::UntilMinute(18 * 60)));
    assert_eq!(awake("que no se duerma", ["for an hour", "60"], ["none", "none"]), span(AwakeSpan::Indefinite));
}

#[test]
fn a_plan_without_steps_is_words_and_nothing_is_done_twice() {
    let step = || Step { command: Command::ShowDay, words: "x".into() };
    assert_eq!(reason::verdict(Vec::new(), AnswerShape::Steps), Verdict::Answer { shape: AnswerShape::Steps });
    assert_eq!(reason::verdict(vec![step(), step()], AnswerShape::Words), Verdict::Act { steps: vec![step()] });
}
