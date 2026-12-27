//! What is remembered of the clipboard.
use jiff::Timestamp;
use kaleido_domain::{Clips, Settings};

fn texts(clips: &Clips) -> Vec<&str> {
    clips.items().iter().map(|clip| clip.text.as_str()).collect()
}

#[test]
fn nothing_is_remembered_unless_asked() {
    assert!(!Settings::default().keeps_clips);
}

#[test]
fn the_newest_goes_first_and_never_twice() {
    let mut clips = Clips::default();
    for (second, text) in ["a", "b", "a"].into_iter().enumerate() {
        clips.record(text.into(), false, Timestamp::from_second(second as i64).unwrap());
    }
    assert_eq!(texts(&clips), ["a", "b"]);
    clips.forget(clips.items()[0].id);
    assert_eq!(texts(&clips), ["b"]);
    clips.clear();
    assert!(clips.items().is_empty());
}

#[test]
fn secrets_blanks_and_giants_are_left_out() {
    let mut clips = Clips::default();
    clips.record("hunter2".into(), true, Timestamp::UNIX_EPOCH);
    clips.record(" \n".into(), false, Timestamp::UNIX_EPOCH);
    clips.record("x".repeat(20_001), false, Timestamp::UNIX_EPOCH);
    assert!(clips.items().is_empty());
    for number in 0..40 {
        clips.record(number.to_string(), false, Timestamp::UNIX_EPOCH);
    }
    assert_eq!((clips.items().len(), texts(&clips)[0]), (30, "39"));
}
