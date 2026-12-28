//! One app's volume, the stream chat and the looks of the island, in both languages.
use jiff::{ZonedDateTime, civil::date, tz::TimeZone};
use kaleido_domain::{ChatEvent, ChatLog, ChatMessage, Command, Settings, SystemTool, Theme, VolumeChange, chat_channel, interpret};

fn read(input: &str) -> Command {
    let now: ZonedDateTime = date(2026, 12, 25).at(15, 0, 0, 0).to_zoned_datetime(TimeZone::UTC).unwrap();
    interpret(input, &now)
}

#[test]
fn one_app_has_its_own_volume() {
    let set = |percent| VolumeChange::Set { percent };
    let step = |points| VolumeChange::Move { points };
    for (input, name, change) in [
        ("pon Spotify al 30%", "Spotify", set(30)), ("pon el volumen de Google Chrome al 20", "Google Chrome", set(20)),
        ("baja el volumen de Spotify", "Spotify", step(-12)), ("súbele a Zoom", "Zoom", step(12)), ("silencia Spotify", "Spotify", set(0)),
        ("baja Spotify al 30%", "Spotify", set(30)),
        ("quita el silencio de Spotify", "Spotify", set(100)), ("set Spotify to 30%", "Spotify", set(30)),
        ("set the volume of Safari to 40 percent", "Safari", set(40)), ("turn down Google Chrome", "Google Chrome", step(-12)),
        ("turn Spotify up", "Spotify", step(12)), ("mute Safari", "Safari", set(0)), ("unmute Safari please", "Safari", set(100)),
    ] {
        assert_eq!(read(input), Command::SetAppVolume { name: name.into(), change }, "{input}");
    }
}

#[test]
fn the_volume_of_the_computer_is_another_thing() {
    for (input, tool) in [
        ("silencia la mac", SystemTool::Mute { on: true }), ("mute", SystemTool::Mute { on: true }), ("mute the sound", SystemTool::Mute { on: true }),
        ("unmute", SystemTool::Mute { on: false }), ("pon el volumen al 30%", SystemTool::SetVolume { percent: 30 }),
        ("baja el volumen de la mac", SystemTool::ChangeVolume { points: -12 }), ("turn the volume down", SystemTool::ChangeVolume { points: -12 }),
        ("mute my microphone", SystemTool::MuteMicrophone { on: true }),
    ] {
        assert_eq!(read(input), Command::System { tool }, "{input}");
    }
    assert!(matches!(read("pon un temporizador de 25 minutos"), Command::StartTimer { .. }));
    assert!(matches!(read("silencia discord"), Command::Call { .. }));
}

#[test]
fn a_volume_stays_between_silence_and_untouched() {
    assert_eq!(VolumeChange::Move { points: -12 }.apply(5), 0);
    assert_eq!(VolumeChange::Move { points: 12 }.apply(95), 100);
    assert_eq!(VolumeChange::Set { percent: 200 }.apply(5), 100);
}

#[test]
fn panels_open_by_asking() {
    for input in ["abre el mezclador", "volumen de las apps", "show me the volume mixer", "mixer"] {
        assert_eq!(read(input), Command::ShowMixer, "{input}");
    }
    for input in ["muéstrame el chat de Twitch", "muestra el chat de Twitch", "abre el chat del directo", "show the stream chat", "twitch chat"] {
        assert_eq!(read(input), Command::ShowChat { on: true }, "{input}");
    }
    for input in ["cierra el chat de Twitch", "oculta el chat del stream", "hide the stream chat"] {
        assert_eq!(read(input), Command::ShowChat { on: false }, "{input}");
    }
    assert!(matches!(read("busca twitch chat"), Command::System { tool: SystemTool::Search { .. } }));
}

#[test]
fn looks_change_by_asking_and_black_is_the_first() {
    for (input, theme) in [
        ("pon el tema océano", Theme::Ocean), ("cambia al tema negro", Theme::Black), ("use the forest theme", Theme::Forest),
        ("change the theme to orchid", Theme::Orchid),
    ] {
        assert_eq!(read(input), Command::SetTheme { theme }, "{input}");
    }
    assert_eq!(Settings::default().theme, Theme::Black);
}

fn said(id: &str, login: &str) -> ChatEvent {
    ChatEvent::Said(ChatMessage::new(id, login, "", None, "hi").unwrap())
}

#[test]
fn what_moderators_remove_disappears() {
    let mut log = ChatLog::default();
    for (id, login) in [("1", "ana"), ("2", "troll"), ("3", "troll"), ("4", "ana")] {
        assert!(log.apply(said(id, login)));
    }
    assert!(log.apply(ChatEvent::Removed { id: "1".into() }) && log.apply(ChatEvent::Silenced { login: "troll".into() }));
    assert_eq!(log.messages().iter().map(|message| message.id.as_str()).collect::<Vec<_>>(), ["4"]);
    assert!(!log.apply(ChatEvent::Removed { id: "9".into() }));
    assert!(log.apply(ChatEvent::Cleared) && log.messages().is_empty());
}

#[test]
fn a_long_chat_forgets_the_oldest() {
    let mut log = ChatLog::default();
    for id in 0..ChatLog::LIMIT + 5 {
        log.apply(said(&id.to_string(), "ana"));
    }
    assert_eq!((log.messages().len(), log.messages()[0].id.as_str()), (ChatLog::LIMIT, "5"));
}

#[test]
fn names_are_legible_and_text_is_clean() {
    let message = |color, text| ChatMessage::new("1", "ana", "Ana", Some(color), text);
    assert_eq!(message(0xFF_FF_FF, "a\u{7}b\n").unwrap().text, "ab");
    assert_eq!(message(0xFF_A9_D6, "x").unwrap().color, 0xFF_A9_D6);
    let blue = message(0x00_00_FF, "x").unwrap().color;
    assert!(blue & 0xFF == 0xFF && blue >> 16 > 0x60, "{blue:06X}");
    assert!(message(0, "x").unwrap().color > 0x60_60_60);
    assert_eq!(message(0, "  \u{1}"), None);
}

#[test]
fn a_channel_can_be_a_name_or_a_link() {
    for text in ["Some_One", "@some_one", "#some_one", "https://www.twitch.tv/some_one/", "twitch.tv/some_one"] {
        assert_eq!(chat_channel(text).as_deref(), Some("some_one"), "{text}");
    }
    for text in ["", "ab", "two words", "a,b,c", "x\r\nJOIN #y", "youtube.com/some"] {
        assert_eq!(chat_channel(text), None, "{text}");
    }
}
