//! Connections, words, volumes and files, without a computer.
use jiff::{Timestamp, tz::TimeZone};
use kaleido_application::{CallError, Outcome, Link, LinkState, LyricsDesk, LyricsState, Shelf, VolumeDesk, WeatherAnswer, WeatherDesk, WeatherError};
use kaleido_domain::{Forecast, MediaKind, MediaReading, NowPlaying, Sky, SystemTool, Town, WeatherStep};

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

#[test]
fn the_weather_is_asked_for_only_when_there_may_be_news() {
    let town = Town::new("Here", 20.97, -89.59).unwrap();
    let mut desk = WeatherDesk::default();
    assert!(!desk.follow(None, true, at(0)) && !desk.follow(Some(&town), false, at(0)));
    assert!(desk.follow(Some(&town), true, at(0)) && !desk.follow(Some(&town), true, at(1)));
    let step = WeatherStep { at: at(0), sky: Sky::Clear, is_night: false, celsius: 20.0 };
    let answer = WeatherAnswer { forecast: Some(Forecast { steps: vec![step] }), stamp: Some("one".into()), expires: Some(at(3600)) };
    desk.answered(&town, Ok(answer), at(2));
    assert_eq!(desk.report(&at(60).to_zoned_datetime(TimeZone::UTC)).unwrap().now, step);
    assert!(!desk.follow(Some(&town), true, at(3600)) && desk.follow(Some(&town), true, at(3600 + 180)));
    // No news: the old forecast stays, and the service rests ten minutes even without a date.
    desk.answered(&town, Ok(WeatherAnswer::default()), at(3800));
    assert_eq!(desk.stamp(), Some("one"));
    assert!(desk.report(&at(3801).to_zoned_datetime(TimeZone::UTC)).is_some() && !desk.follow(Some(&town), true, at(4399)));
    let other = Town::new("There", 0.0, 0.0).unwrap();
    assert!(desk.follow(Some(&other), true, at(3802)) && desk.stamp().is_none());
    assert!(desk.report(&at(3802).to_zoned_datetime(TimeZone::UTC)).is_none());
    desk.answered(&town, Err(WeatherError::Busy), at(3803));
    assert!(!desk.has_failed() && desk.is_asking());
}

#[test]
fn a_weather_service_in_trouble_is_left_alone_longer_each_time() {
    let town = Town::new("Here", 0.0, 0.0).unwrap();
    let mut desk = WeatherDesk::default();
    let mut now = 0;
    for pause in [60, 120, 240, 480] {
        assert!(desk.follow(Some(&town), true, at(now)));
        desk.answered(&town, Err(WeatherError::Unreachable), at(now));
        assert!(desk.has_failed() && !desk.follow(Some(&town), true, at(now + pause - 1)));
        now += pause;
    }
    assert!(desk.follow(Some(&town), true, at(now)));
    desk.answered(&town, Err(WeatherError::Busy), at(now));
    assert!(!desk.follow(Some(&town), true, at(now + 3599)) && desk.follow(Some(&town), true, at(now + 3600)));
}

#[test]
fn an_app_with_a_changed_volume_stays_on_the_list() {
    let mut desk = VolumeDesk::default();
    desk.set("quiet".into(), 40);
    desk.set("playing".into(), 40);
    let known = ["quiet".to_owned(), "playing".into(), "untouched".into()];
    assert_eq!(desk.silent(&["playing".into()], &known), ["quiet"]);
}

#[test]
fn only_a_closed_or_slow_chat_app_solves_itself() {
    assert!(CallError::NotRunning.is_passing() && CallError::Unreachable.is_passing());
    assert!(!CallError::NotAllowed.is_passing() && !CallError::UnknownApp.is_passing() && !CallError::Failed("no".into()).is_passing());
}

#[test]
fn each_tool_tells_its_own_result() {
    assert_eq!(Outcome::of(&SystemTool::CreateNote { text: "a".into() }), Outcome::NoteSaved);
    assert_eq!(Outcome::of(&SystemTool::MuteMicrophone { on: true }), Outcome::Microphone { is_on: false });
    assert_eq!(Outcome::of(&SystemTool::SleepDisplay), Outcome::Done);
    assert_eq!(Outcome::of_copy(&SystemTool::ReadScreen, String::new()), Outcome::NoText);
    assert_eq!(Outcome::of_copy(&SystemTool::ReadScreen, "a".into()), Outcome::Copied { text: "a".into(), is_answer: true });
    assert_eq!(Outcome::of_copy(&SystemTool::PickColor, "#FFF".into()), Outcome::Copied { text: "#FFF".into(), is_answer: false });
}
