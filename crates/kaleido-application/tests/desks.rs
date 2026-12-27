//! Connections, words, volumes and files, without a computer.
use jiff::Timestamp;
use kaleido_application::{Link, LinkState, LyricsDesk, LyricsState, Shelf, VolumeDesk};
use kaleido_domain::{MediaKind, MediaReading, NowPlaying};

fn at(second: i64) -> Timestamp {
    Timestamp::from_second(second).unwrap()
}

#[test]
fn a_link_waits_between_attempts() {
    let mut link = Link::new(20);
    assert!(link.is_due(at(0)));
    let first = link.begin(at(0)).unwrap();
    assert_eq!((link.begin(at(0)), link.state()), (None, LinkState::Connecting));
    assert!(link.failed(first, true) && !link.is_due(at(19)) && link.is_due(at(20)));
    let second = link.begin(at(20)).unwrap();
    assert!(link.failed(second, false) && !link.is_due(at(99)));
    link.retry();
    assert!(link.is_due(at(21)));
}

#[test]
fn a_link_ignores_late_news() {
    let mut link = Link::new(20);
    let first = link.begin(at(0)).unwrap();
    // It may close before anyone learns that it opened.
    assert!(link.closed(first, at(5)) && !link.opened(first));
    assert_eq!((link.state(), link.is_due(at(24)), link.is_due(at(25))), (LinkState::Off, false, true));
    let second = link.begin(at(25)).unwrap();
    link.leave();
    assert!(!link.opened(second) && !link.takes(second) && link.is_due(at(25)));
}

fn song(title: &str) -> NowPlaying {
    let (app_id, artist) = ("com.spotify.client".into(), "Nobody".into());
    let reading = MediaReading { app_id, title: title.into(), artist, is_playing: true, duration: 100.0, position: 0.0, measured_at: 0.0 };
    NowPlaying { kind: MediaKind::Player, reading }
}

#[test]
fn a_song_is_looked_up_once_and_only_when_wanted() {
    let (mut desk, one, two) = (LyricsDesk::default(), song("One"), song("Two"));
    assert!(!desk.follow(Some(&one), false, at(0)));
    assert!(desk.follow(Some(&one), true, at(0)) && !desk.follow(Some(&one), true, at(0)));
    assert!(desk.follow(Some(&two), true, at(0)));
    desk.found(&one, LyricsState::Missing, at(1));
    assert_eq!(desk.state(), &LyricsState::Searching);
    assert!(!desk.follow(Some(&one), true, at(1)));
    assert_eq!(desk.state(), &LyricsState::Missing);
}

#[test]
fn a_failed_search_gives_the_service_a_rest() {
    let (mut desk, one) = (LyricsDesk::default(), song("One"));
    desk.follow(Some(&one), true, at(0));
    desk.found(&one, LyricsState::Failed, at(0));
    desk.retry();
    assert!(!desk.follow(Some(&one), true, at(29)) && desk.follow(Some(&one), true, at(30)));
}

#[test]
fn only_the_last_volume_waits() {
    let mut desk = VolumeDesk::default();
    assert!(desk.set("a".into(), 80));
    assert!(!desk.set("a".into(), 60) && !desk.set("a".into(), 30));
    assert_eq!((desk.made("a", 80), desk.made("a", 30)), (Some(30), None));
    assert!(desk.set("a".into(), 100) && desk.volumes().is_empty());
    desk.set("b".into(), 10);
    desk.failed("b");
    assert_eq!(desk.volume("b"), 100);
}

#[test]
fn the_shelf_keeps_the_newest_files_once() {
    let mut shelf = Shelf::default();
    shelf.add(vec!["a".into(), "b".into()]);
    shelf.add(vec!["b".into(), "c".into()]);
    assert_eq!(shelf.files(), ["b", "c", "a"]);
    shelf.keep(&["a".into(), "c".into()]);
    assert_eq!(shelf.files(), ["c", "a"]);
    shelf.add((0..20).map(|number| number.to_string()).collect());
    assert_eq!(shelf.files().len(), 12);
}
