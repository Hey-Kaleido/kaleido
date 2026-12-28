//! How agents are opened, and small rules about calls and recordings.
use kaleido_domain::{AgentKind, Recorder, call_app_id, recorder_to_stop};

#[test]
fn a_question_is_one_word_that_is_never_an_option() {
    for kind in AgentKind::ALL {
        assert_eq!(kind.launch(None).len(), 1);
        let words = kind.launch(Some("--help 'me'"));
        assert!(words.len() == 3 && words[1].starts_with('-') && words[2] == "--help 'me'", "{words:?}");
    }
}

#[test]
fn an_application_id_has_only_digits() {
    assert_eq!(call_app_id(" 12 34a\u{663}"), "1234");
}

#[test]
fn the_own_recording_is_stopped_first() {
    let stops = [recorder_to_stop(true, true), recorder_to_stop(false, true), recorder_to_stop(false, false)];
    assert_eq!(stops, [Some(Recorder::Kaleido), Some(Recorder::Studio), None]);
}
