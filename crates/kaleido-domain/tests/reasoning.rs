//! What a model reads becomes a command only with what the user said.
use jiff::{ZonedDateTime, civil::date, tz::TimeZone};
use kaleido_domain::{Accepts, AwakeSpan, Command, MissingDetail, SystemTool, is_plain_order, reason};

fn now() -> ZonedDateTime {
    date(2026, 12, 25).at(15, 0, 0, 0).to_zoned_datetime(TimeZone::UTC).unwrap()
}

/// The command for a request whose tool and values the model already read.
fn command(request: &str, way: &str, values: &[&str]) -> Option<Command> {
    let answers = ["", "", way].map(str::to_owned);
    let values: Vec<_> = values.iter().map(|value| (*value).to_owned()).collect();
    reason::deliberate(request, &answers, &now())?.command(request, &values, &now())
}

#[test]
fn every_tool_of_a_loose_example_is_in_the_menu() {
    let form = reason::choice_form("hola");
    let Accepts::OneOf { options } = &form.fields.last().unwrap().accepts else { panic!("no list") };
    for language in ["en", "es", "pt", "fr"] {
        let path = format!("{}/../../locale/languages/{language}/loose.toml", env!("CARGO_MANIFEST_DIR"));
        let ways: toml::Table = toml::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        for way in ways.keys() {
            assert!(options.contains(way), "{language}/loose.toml has an unknown tool: {way}");
        }
    }
}

#[test]
fn the_model_sees_the_closest_requests_and_the_best_one_last() {
    let question = reason::choice_form("ponme salsa de la buena").question;
    let last = question.lines().rfind(|line| line.contains("->")).unwrap();
    assert_eq!(last, "\"ponme salsa\" -> play_music");
}

#[test]
fn a_tool_outside_the_menu_is_nothing() {
    assert_eq!(command("borra todo", "erase_disk", &[]), None);
}

#[test]
fn moments_come_from_the_words_and_never_from_the_model() {
    let Some(Command::CreateEvent { title, start, .. }) = command("tengo cita con el doctor el martes a las 10", "calendar_event", &["cita con el doctor"]) else { panic!() };
    assert_eq!((title.as_str(), start.to_string().as_str()), ("Cita con el doctor", "2026-12-29T10:00:00Z"));
    assert_eq!(command("pon una junta con Ana", "calendar_event", &["junta con Ana"]), Some(Command::Incomplete { missing: MissingDetail::Time }));
    assert_eq!(command("ponme un timer de 15", "start_timer", &[]), Some(Command::StartTimer { minutes: 15 }));
    let awake = command("voy a dejar bajando algo, que no se duerma", "keep_awake", &[]);
    assert_eq!(awake, Some(Command::StartAwake { span: AwakeSpan::Indefinite }));
}

#[test]
fn invented_values_are_not_used() {
    assert_eq!(command("métete a la página del banco", "open_website", &["example.com"]), None);
    assert_eq!(command("ya no quiero ver ese programa", "close_app", &["Slack"]), None);
    let search = command("dónde hay tacos cerca", "search", &["maps", "restaurants"]);
    let Some(Command::System { tool: SystemTool::Search { query, .. } }) = search else { panic!("{search:?}") };
    assert_eq!(query, "dónde hay tacos cerca");
}

#[test]
fn values_keep_the_words_of_the_user() {
    let play = |request: &str, what: &str| match command(request, "play_music", &[what]) {
        Some(Command::PlayMusic { query, .. }) => query,
        other => panic!("{other:?}"),
    };
    assert_eq!(play("ponme a José José", "José José"), "José José");
    assert_eq!(play("ponme música para correr", "music for running"), "música para correr");
    let note = command("escribe en mis notas que debo 200 a Memo", "write_note", &["200 a Memo"]);
    assert_eq!(note, Some(Command::System { tool: SystemTool::CreateNote { text: "Debo 200 a Memo".into() } }));
}

#[test]
fn a_sentence_repeated_as_a_song_is_a_doubt() {
    let request = "estoy un poco aburrido";
    let choice = reason::deliberate(request, &["", "", "play_music"].map(str::to_owned), &now()).unwrap();
    let command = choice.command(request, &[request.into()], &now()).unwrap();
    assert!(choice.is_doubtful(request, &command));
}

#[test]
fn only_whole_orders_skip_the_model() {
    for order in ["pausa", "Siguiente canción", "pausa y apaga la pantalla", "cuánto es 20 por 3", "what can you do?"] {
        assert!(is_plain_order(order, &now()), "{order}");
    }
    for loose in ["pon alguna canción relajante en Spotify", "ya no quiero pausa", "me duelen los ojos"] {
        assert!(!is_plain_order(loose, &now()), "{loose}");
    }
}

#[test]
fn requests_are_told_apart_without_breaking_lists() {
    let split = |text: &str| reason::requests(text, &now());
    assert_eq!(split("abre Notas y ponme algo de rock"), ["abre Notas", "ponme algo de rock"]);
    assert_eq!(split("busca recetas de mole y pozole").len(), 1);
    assert_eq!(split("está lentísima la compu, qué tiene").len(), 1);
    assert_eq!(split("remind me to call Ana and write to Luis").len(), 1);
}
