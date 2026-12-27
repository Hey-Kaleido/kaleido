//! When answers are said out loud, and which part of them.
use kaleido_domain::{Settings, SpeechMoment, SpeechSettings, spoken};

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
fn only_the_beginning_is_heard() {
    assert_eq!(say("Paris. It is in France. It has a tower."), "Paris. It is in France.");
    assert_eq!(say("Son 3.5 km. Llegas en 10 min. Hay tráfico."), "Son 3.5 km. Llegas en 10 min.");
    let endless = say(&"palabra ".repeat(100));
    assert!(endless.chars().count() <= 261 && endless.ends_with("palabra…"), "{endless}");
}

#[test]
fn symbols_and_addresses_are_never_heard() {
    assert_eq!(say("**Yes**, see [the guide](https://example.com/a) or https://example.com now."), "Yes, see the guide or now.");
    assert_eq!(say("## Ideas\n- Tacos\n- Sopa"), "Ideas. Tacos.");
    assert_eq!(say("Run this:\n```\nrm -rf /\n```"), "Run this:");
    assert_eq!(say("a [b c"), "a [b c.");
    assert!(spoken("```\ncode\n```", &on(), ASKED).is_empty());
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
