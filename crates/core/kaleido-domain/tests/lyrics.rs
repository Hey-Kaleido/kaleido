//! Words that follow the music. Every line here is invented.
use kaleido_domain::{LyricLine, Lyrics, MediaReading, NowPlaying, SongQuery};

fn playing(app_id: &str, artist: &str, duration: f64) -> NowPlaying {
    let reading = MediaReading {
        app_id: app_id.into(), title: "Paper Boats".into(), artist: artist.into(), is_playing: true, duration, position: 0.0, measured_at: 0.0,
    };
    NowPlaying::new(reading).unwrap()
}

#[test]
fn lines_follow_the_position() {
    let lyrics = Lyrics::timed("[ar:Nobody]\n[00:10.00] one\n[00:20.50] two\n[01:05.00]\nnot a line").unwrap();
    assert_eq!(lyrics.lines.iter().map(|line| line.at).collect::<Vec<_>>(), [10.0, 20.5, 65.0]);
    for (position, expected) in [(0.0, None), (9.9, None), (10.0, Some(0)), (20.4, Some(0)), (30.0, Some(1)), (500.0, Some(2))] {
        assert_eq!(lyrics.line_at(position), expected, "{position}");
    }
}

#[test]
fn a_repeated_line_is_sung_each_time() {
    let lyrics = Lyrics::timed("[00:30.00][00:10.00] again\n[00:20.00] other").unwrap();
    assert_eq!(lyrics.lines.iter().map(|line| line.text.as_str()).collect::<Vec<_>>(), ["again", "other", "again"]);
}

#[test]
fn the_offset_moves_every_line() {
    let lyrics = Lyrics::timed("[offset:+500]\n[00:00.20] early\n[00:02.00] late").unwrap();
    assert_eq!(lyrics.lines.iter().map(|line| line.at).collect::<Vec<_>>(), [0.0, 1.5]);
}

#[test]
fn broken_files_are_not_lyrics() {
    for text in ["", "[xx:yy] a", "[00:99.00] a", "[ti:Name]", "[00:01.00]", "[00:01.00"] {
        assert_eq!(Lyrics::timed(text), None, "{text}");
    }
    assert_eq!(Lyrics::plain("  \n "), None);
    let plain = Lyrics::plain("one\n\ntwo").unwrap();
    assert_eq!((plain.lines.len(), plain.line_at(10.0)), (3, None));
    assert_eq!(plain.lines[0], LyricLine { at: 0.0, text: "one".into() });
}

#[test]
fn only_songs_are_looked_up() {
    assert!(SongQuery::new(&playing("com.spotify.client", "Nobody", 180.0)).is_some());
    assert!(SongQuery::new(&playing("com.apple.Safari", "Nobody", 180.0)).is_none());
    assert!(SongQuery::new(&playing("com.spotify.client", "", 180.0)).is_none());
    assert!(SongQuery::new(&playing("com.spotify.client", "Nobody", 0.0)).is_none());
}
