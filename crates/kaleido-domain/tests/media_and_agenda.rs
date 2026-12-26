//! Media and agenda rules.
use jiff::{Timestamp, ZonedDateTime, civil::date, tz::TimeZone};
use kaleido_domain::{MediaKind, MediaReading, Meeting, NowPlaying, find_call_link, next_meeting, remaining_today};

fn video() -> MediaReading {
    MediaReading {
        app_id: "com.google.Chrome".into(),
        title: "A talk - YouTube".into(),
        artist: "Someone - Topic".into(),
        is_playing: true,
        duration: 100.0,
        position: 90.0,
        measured_at: 1000.0,
    }
}

#[test]
fn a_browser_video_is_cleaned_and_recognized() {
    let playing = NowPlaying::new(video()).unwrap();
    assert_eq!(playing.kind, MediaKind::Browser);
    assert_eq!((playing.reading.title.as_str(), playing.reading.artist.as_str()), ("A talk", "Someone"));
    assert_eq!(NowPlaying::new(MediaReading { app_id: "com.spotify.client".into(), ..video() }).unwrap().kind, MediaKind::Player);
    assert_eq!(NowPlaying::new(MediaReading { title: "  ".into(), ..video() }), None);
}

#[test]
fn position_advances_only_while_playing_and_never_passes_the_end() {
    let playing = NowPlaying::new(video()).unwrap();
    assert_eq!(playing.position_at(1005.0), 95.0);
    assert_eq!(playing.position_at(1060.0), 100.0);
    let paused = NowPlaying::new(MediaReading { is_playing: false, ..video() }).unwrap();
    assert_eq!(paused.position_at(1060.0), 90.0);
    let live = NowPlaying::new(MediaReading { duration: f64::INFINITY, ..video() }).unwrap();
    assert_eq!(live.reading.duration, 0.0);
}

#[test]
fn only_real_call_links_count() {
    let find = |text: &str| find_call_link(&[text.to_owned()]);
    assert_eq!(find("Join: <https://teams.microsoft.com/l/meetup-join/abc>").as_deref(), Some("https://teams.microsoft.com/l/meetup-join/abc"));
    assert_eq!(find("Docs https://example.com, call https://us02web.zoom.us/j/123.").as_deref(), Some("https://us02web.zoom.us/j/123"));
    for fake in ["https://evilzoom.us/j/1", "https://zoom.us.example.com/j/1", "https://zoom.us@example.com/j/1", "http://zoom.us/j/1", "Room 3"] {
        assert_eq!(find(fake), None, "{fake}");
    }
}

#[test]
fn the_day_keeps_only_what_is_left() {
    let zone = TimeZone::get("America/Mexico_City").unwrap();
    let at = |day: i8, hour: i8| -> ZonedDateTime { date(2026, 12, day).at(hour, 0, 0, 0).to_zoned_datetime(zone.clone()).unwrap() };
    let meeting = |id: &str, start: Timestamp, end: Timestamp| Meeting { id: id.into(), title: id.into(), start, end, is_all_day: false, join_url: None };
    let day = [
        meeting("past", at(25, 8).timestamp(), at(25, 9).timestamp()),
        meeting("current", at(25, 11).timestamp(), at(25, 13).timestamp()),
        meeting("evening", at(25, 20).timestamp(), at(25, 21).timestamp()),
        meeting("tomorrow", at(26, 9).timestamp(), at(26, 10).timestamp()),
    ];
    let left: Vec<_> = remaining_today(&day, &at(25, 12)).into_iter().map(|meeting| meeting.id.as_str()).collect();
    assert_eq!(left, ["current", "evening"]);
    assert_eq!(next_meeting(&day, at(25, 12).timestamp()).unwrap().id, "evening");
    assert_eq!(next_meeting(&day, at(25, 22).timestamp()).unwrap().id, "tomorrow");
}
