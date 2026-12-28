//! When answers are said out loud, and which part of them.
use kaleido_domain::{Settings, SpeechMoment, SpeechSettings, spoken, without_reactions};

const ASKED: SpeechMoment = SpeechMoment { asked_by_voice: true, asked_aloud: false, in_meeting: false, is_muted: false };

fn on() -> SpeechSettings {
    SpeechSettings { enabled: true, ..Default::default() }
}

fn say(text: &str) -> String {
    spoken(text, &on(), ASKED).concat()
}

#[test]
fn silence_is_the_default() {
    assert!(!Settings::default().speech.enabled);
    assert!(spoken("Hello.", &SpeechSettings::default(), ASKED).is_empty());
}

#[test]
fn only_a_spoken_question_gets_a_spoken_answer() {
    assert_eq!(spoken("Hello.", &on(), ASKED), ["Hello."]);
    for moment in [
        SpeechMoment { asked_by_voice: false, ..ASKED }, SpeechMoment { in_meeting: true, ..ASKED }, SpeechMoment { is_muted: true, ..ASKED },
    ] {
        assert!(spoken("Hello.", &on(), moment).is_empty(), "{moment:?}");
    }
}

#[test]
fn an_answer_is_heard_to_its_end_unless_it_is_very_long() {
    let joke = "¡Claro! ¿Por qué el tomate se puso rojo? Porque vio al huevo. ¡Ja, ja!";
    assert_eq!(spoken(joke, &on(), ASKED), ["¡Claro! ¿Por qué el tomate se puso rojo?", "Porque vio al huevo. ¡Ja, ja!"]);
    assert_eq!(spoken("Son 3.5 km. Llegas en 10 min. Hay tráfico.", &on(), ASKED), ["Son 3.5 km. Llegas en 10 min.", "Hay tráfico."]);
    let endless = say(&"Una frase cualquiera. ".repeat(100));
    assert!((600..=700).contains(&endless.chars().count()) && endless.ends_with("cualquiera."), "{endless}");
}

#[test]
fn symbols_and_addresses_are_never_heard() {
    assert_eq!(say("**Yes**, see [the guide](https://example.com/a) or https://example.com now."), "Yes, see the guide or now.");
    assert_eq!(say("## Ideas\n- Tacos\n- Sopa"), "Ideas. Tacos.Sopa.");
    assert_eq!(say("Run this:\n```\nrm -rf /\n```"), "Run this:");
    assert_eq!(say("a [b c"), "a [b c.");
    assert!(spoken("```\ncode\n```", &on(), ASKED).is_empty());
}

#[test]
fn faces_that_sound_are_heard_and_the_others_are_not() {
    assert_eq!(say("😂 No puedo creerlo 🎉"), "<laugh> No puedo creerlo.");
    assert_eq!(say("Ay 😮\u{200D}💨 qué día. 😂😂"), "Ay <sigh> qué día. <laugh>");
    assert_eq!(without_reactions("<laugh> No <sigh> puede ser."), "No puede ser.");
    assert!(spoken("🎉", &on(), ASKED).is_empty());
}

#[test]
fn what_was_asked_aloud_is_heard_whole() {
    let aloud = SpeechMoment { asked_aloud: true, ..Default::default() };
    let say = |text: &str| spoken(text, &SpeechSettings::default(), aloud);
    assert_eq!(say("One. Two. Three. Four… Five."), ["One. Two.", "Three. Four…", "Five."]);
    let endless = "palabra ".repeat(100);
    assert_eq!(say(&endless).join(" "), endless.trim().to_owned() + ".");
    assert!(spoken("One.", &SpeechSettings::default(), SpeechMoment { is_muted: true, ..aloud }).is_empty());
    assert!(spoken("One.", &SpeechSettings::default(), SpeechMoment { in_meeting: true, ..aloud }).is_empty());
}
