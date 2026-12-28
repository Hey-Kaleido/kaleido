//! Several requests in one sentence, and requests about the browser.
use jiff::ZonedDateTime;
use kaleido_domain::{
    Browser, BrowserAction, Command, MusicAction, MusicService, SearchPlace, SystemTool, catalog::read_steps, interpret, interpret_steps, pick_tab,
};

fn now() -> ZonedDateTime {
    "2026-12-25T15:00:00+00:00[UTC]".parse().unwrap()
}

fn steps(sentence: &str) -> Vec<Command> {
    interpret_steps(sentence, &now()).into_iter().map(|step| step.command).collect()
}

fn tab(action: BrowserAction, browser: Option<Browser>) -> Command {
    Command::Browser { action, browser }
}

fn music(action: MusicAction, service: Option<MusicService>) -> Command {
    Command::Music { action, service }
}

#[test]
fn each_request_becomes_a_step_that_knows_the_one_before() {
    let spotify = Some(MusicService::Spotify);
    for sentence in ["abre Spotify y pon música", "open Spotify and then play music", "abre Spotify, pon música", "ouvre Spotify puis mets de la musique"] {
        let found = steps(sentence);
        assert!(matches!(&found[..], [Command::System { tool: SystemTool::OpenApp { .. } }, last] if *last == music(MusicAction::Play, spotify)), "{found:?}");
    }
    let found = steps("abre Chrome y busca vuelos a Cancún");
    assert_eq!(found[1], tab(BrowserAction::Search { query: "vuelos a Cancún".into() }, Some(Browser::Chrome)));
    assert_eq!(steps("modo oscuro, sube el volumen y pon un timer de 25 minutos").len(), 3);
    let words: Vec<_> = interpret_steps("Abre Spotify, y luego pausa", &now()).into_iter().map(|step| step.words).collect();
    assert_eq!(words, ["Abre Spotify", "pausa"]);
}

#[test]
fn one_request_with_an_and_stays_whole() {
    for sentence in [
        "recuérdame comprar leche y pan", "recuérdame llamar a Ana y abrir Spotify", "anota pausa y siguiente", "play Simon and Garfunkel",
        "agenda junta con Ana y Luis mañana a las 4", "busca pan y queso", "qué es la vida y la muerte", "y", "",
    ] {
        assert_eq!(steps(sentence), [interpret(sentence, &now())], "{sentence}");
    }
}

#[test]
fn the_browser_is_the_one_the_user_names() {
    assert_eq!(steps("abre una pestaña nueva en Chrome"), [tab(BrowserAction::NewTab, Some(Browser::Chrome))]);
    assert_eq!(steps("close this tab"), [tab(BrowserAction::CloseTab, None)]);
    assert_eq!(steps("ve a la pestaña de Gmail"), [tab(BrowserAction::FindTab { name: "Gmail".into() }, None)]);
    assert_eq!(steps("abre github.com en Safari"), [tab(BrowserAction::Open { address: "github.com".into() }, Some(Browser::Safari))]);
    assert_eq!(steps("search for flights in Firefox"), [tab(BrowserAction::Search { query: "flights".into() }, Some(Browser::Firefox))]);
    assert_eq!(steps("busca gatos en YouTube"), [Command::System { tool: SystemTool::Search { place: SearchPlace::YouTube, query: "gatos".into() } }]);
    assert!(tab(BrowserAction::CloseTab, None).needs_confirmation() && !tab(BrowserAction::NewTab, None).needs_confirmation());
}

#[test]
fn players_obey_more_than_play_and_pause() {
    assert_eq!(steps("pausa Spotify"), [music(MusicAction::Pause, Some(MusicService::Spotify))]);
    assert_eq!(steps("turn on shuffle"), [music(MusicAction::Shuffle, None)]);
    assert_eq!(steps("quita el modo aleatorio"), [music(MusicAction::InOrder, None)]);
    assert_eq!(steps("me gusta esta canción"), [music(MusicAction::Favorite, None)]);
    assert_eq!(steps("¿qué canción es esta?"), [Command::NameSong]);
}

#[test]
fn a_model_plans_only_with_valid_steps() {
    let plan = read_steps("open_app|named|Spotify\nplay_music|none|any\n", &now()).unwrap();
    assert_eq!(plan[1], music(MusicAction::Play, Some(MusicService::Spotify)));
    assert_eq!(read_steps("open_app|mail|Mail\nSure!", &now()), None);
    assert_eq!(read_steps(&"show_battery\n".repeat(6), &now()), None);
    assert_eq!(read_steps("", &now()), None);
}

#[test]
fn a_tab_is_found_by_its_site_or_its_title() {
    let tabs = [("Inbox (3)", "https://mail.google.com/mail"), ("Kaleido", "https://github.com/a/b"), ("How to bake bread", "https://www.example.com/x")];
    let tabs = tabs.map(|(title, address)| (title.to_owned(), address.to_owned()));
    assert_eq!([pick_tab("github", &tabs), pick_tab("inbox", &tabs), pick_tab("bread", &tabs), pick_tab("bank", &tabs)], [Some(1), Some(0), Some(2), None]);
}

#[test]
fn the_help_card_example_is_two_steps_in_every_language() {
    let sentences = [
        "Open Calendar and set a timer for 25 minutes", "Abre Calendario y pon un temporizador de 25 minutos",
        "Abra o Calendário e coloque um timer de 25 minutos", "Ouvre Calendrier et mets un minuteur de 25 minutes",
    ];
    for sentence in sentences {
        let steps = steps(sentence);
        assert!(matches!(&steps[..], [Command::System { tool: SystemTool::OpenApp { .. } }, Command::StartTimer { minutes: 25 }]), "{sentence}: {steps:?}");
    }
}
