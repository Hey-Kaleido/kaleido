//! Opening apps by name, by kind and in either language.
use jiff::{ZonedDateTime, civil::date, tz::TimeZone};
use kaleido_domain::{AppMatch, AppRole, CallAction, Command, SystemTool, interpret, match_app};

fn now() -> ZonedDateTime {
    date(2026, 12, 25).at(15, 0, 0, 0).to_zoned_datetime(TimeZone::UTC).unwrap()
}

fn opened(input: &str) -> Option<AppRole> {
    match interpret(input, &now()) {
        Command::System { tool: SystemTool::OpenApp { role, .. } } => role,
        other => panic!("{input}: {other:?}"),
    }
}

fn apps(names: &[&str]) -> Vec<Vec<String>> {
    names.iter().map(|names| names.split('|').map(String::from).collect()).collect()
}

fn app(index: u32) -> AppMatch {
    AppMatch::App { index }
}

#[test]
fn a_kind_of_app_is_understood_in_both_languages() {
    for (role, phrases) in [
        (AppRole::Calendar, ["abre el calendario", "abre mi agenda", "open my calendar", "open Calendar"]),
        (AppRole::Browser, ["abre el navegador", "abre internet", "open my browser", "open the web browser"]),
        (AppRole::Mail, ["abre mi correo", "revisa mi correo", "check my inbox", "open the email app"]),
        (AppRole::Music, ["quiero escuchar algo", "abre la música", "I want to listen to something", "open the music player"]),
        (AppRole::Notes, ["abre mis notas", "muéstrame mis notas", "show me my notes", "open notes"]),
        (AppRole::Terminal, ["abre la terminal", "necesito la consola", "open the terminal", "I need the command line"]),
    ] {
        for phrase in phrases {
            assert_eq!(opened(phrase), Some(role), "{phrase}");
        }
    }
    assert_eq!(opened("abre Spotify"), None);
}

#[test]
fn soft_requests_never_guess_an_app() {
    for phrase in ["necesito unas vacaciones", "show me something funny", "i need a plan for tomorrow", "revisa este texto"] {
        assert!(!matches!(interpret(phrase, &now()), Command::System { .. }), "{phrase}");
    }
    assert_eq!(interpret("show me my calendar", &now()), Command::ShowDay);
}

#[test]
fn the_computers_language_does_not_matter() {
    let (spanish, english) = (apps(&["Calendario|Calendar", "Notas|Notes"]), apps(&["Calendar", "Notes"]));
    for wanted in ["Calendar", "calendario"] {
        let role = Some(AppRole::Calendar);
        assert_eq!(match_app(wanted, role, &spanish), app(0), "{wanted}");
        assert!(matches!(match_app(wanted, role, &english), AppMatch::App { index: 0 } | AppMatch::Default { role: AppRole::Calendar }), "{wanted}");
    }
}

#[test]
fn an_exact_name_wins_and_doubts_are_asked() {
    let installed = apps(&["Google Chrome", "Chrome Remote Desktop", "Visual Studio Code", "Xcode", "Notas", "Notas de voz", "Browser", "Música|Music"]);
    assert_eq!(match_app("notas", None, &installed), app(4));
    assert_eq!(match_app("musica", None, &installed), app(7));
    assert_eq!(match_app("browser", Some(AppRole::Browser), &installed), app(6));
    assert_eq!(match_app("navegador", Some(AppRole::Browser), &installed), AppMatch::Default { role: AppRole::Browser });
    assert_eq!(match_app("chrome", None, &installed), AppMatch::Several { indexes: vec![0, 1] });
    assert_eq!(match_app("code", None, &installed), app(2));
    assert_eq!(match_app("studio co", None, &installed), app(2));
    assert_eq!(match_app("visualstudio", None, &installed), app(2));
    for unknown in ["x", "", "photoshop"] {
        assert_eq!(match_app(unknown, None, &installed), AppMatch::Nothing, "{unknown}");
    }
}

#[test]
fn microphone_calls_and_clips() {
    let mute = |on| Command::System { tool: SystemTool::MuteMicrophone { on } };
    for (phrase, on) in [
        ("silencia mi micrófono", true), ("apaga el micro", true), ("mute my mic", true), ("turn off the microphone", true),
        ("activa el micrófono", false), ("abre el micrófono", false), ("unmute my microphone", false), ("turn on the mic", false),
    ] {
        assert_eq!(interpret(phrase, &now()), mute(on), "{phrase}");
    }
    for (phrase, action) in [
        ("silénciame en Discord", CallAction::Mute), ("mute me on Discord", CallAction::Mute), ("unmute me on Discord", CallAction::Unmute),
        ("ensordéceme", CallAction::Deafen), ("deafen", CallAction::Deafen), ("undeafen", CallAction::Undeafen),
        ("salte de la llamada", CallAction::Leave), ("leave the call", CallAction::Leave),
    ] {
        assert_eq!(interpret(phrase, &now()), Command::Call { action }, "{phrase}");
    }
    for phrase in ["¿qué copié?", "historial del portapapeles", "what did I copy?", "show my clipboard history"] {
        assert_eq!(interpret(phrase, &now()), Command::ShowClips, "{phrase}");
    }
    for phrase in ["¿cómo va el procesador?", "how much memory am I using", "¿cómo va la gpu?", "how is the graphics card doing?"] {
        assert_eq!(interpret(phrase, &now()), Command::System { tool: SystemTool::Load }, "{phrase}");
    }
    assert_eq!(interpret("silencia la mac", &now()), Command::System { tool: SystemTool::Mute { on: true } });
    assert!(matches!(interpret("recuérdame llamar a Ana y apagar el micro", &now()), Command::CreateReminder { .. }));
}
