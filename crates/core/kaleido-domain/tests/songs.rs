//! Which links are music, and which title a name means.
use kaleido_domain::{Command, MusicAction, MusicPlace, MusicService, SavedMusic, interpret, keep_music, matching_titles, music_places, pick_title, spotify_page, spotify_uri};

const ID: &str = "37i9dQZF1DXcBWIGoYBM5M";

fn heard(sentence: &str) -> Command {
    interpret(sentence, &"2026-12-25T15:00:00+00:00[UTC]".parse().unwrap())
}

fn named(query: &str, service: Option<MusicService>) -> Command {
    Command::PlayMusic { query: query.into(), service }
}

#[test]
fn only_spotify_links_are_kept() {
    let uri = format!("spotify:playlist:{ID}");
    for link in [&uri, &format!("https://open.spotify.com/playlist/{ID}?si=abc"), &format!(" https://open.spotify.com/intl-es/playlist/{ID}/ ")] {
        assert_eq!(spotify_uri(link).as_deref(), Some(uri.as_str()), "{link}");
    }
    assert_eq!(spotify_page(&uri), Some(format!("https://open.spotify.com/playlist/{ID}")));
    for other in [
        "", "spotify", "spotify:playlist:short", "https://open.spotify.com/", &format!("https://open.spotify.com.evil.com/playlist/{ID}"),
        &format!("spotify:user:{ID}"), &format!("spotify:track:{}\"", &ID[1..]), &format!("http://open.spotify.com/track/{ID}"),
    ] {
        assert_eq!(spotify_uri(other), None, "{other}");
    }
}

#[test]
fn a_title_is_found_by_part_of_its_name() {
    let titles = ["Gym".to_owned(), "Música para dormir".into(), "Road trip 2026".into()];
    assert_eq!([pick_title("gym", &titles), pick_title("dormir", &titles), pick_title("road trip", &titles)], [Some(0), Some(1), Some(2)]);
    assert_eq!([pick_title("jazz", &titles), pick_title("", &titles)], [None, None]);
}

#[test]
fn music_is_asked_for_by_name() {
    assert_eq!(heard("pon la playlist Gym"), named("Gym", None));
    assert_eq!(heard("reproduce Luna Azul en Spotify"), named("Luna Azul", Some(MusicService::Spotify)));
    assert_eq!(heard("play Paper Boats on Apple Music"), named("Paper Boats", Some(MusicService::AppleMusic)));
    assert_eq!(heard("quiero escuchar Marea Norte"), named("Marea Norte", None));
}

#[test]
fn plain_controls_are_still_controls() {
    for sentence in ["reproduce", "play", "play some music", "pon música", "reproduce la música", "play the video", "reproduce el video"] {
        assert_eq!(heard(sentence), Command::Music { action: MusicAction::Play, service: None }, "{sentence}");
    }
    assert_eq!(heard("play the next song"), Command::Music { action: MusicAction::Next, service: None });
}

#[test]
fn what_the_user_keeps_is_looked_at_first() {
    assert_eq!(music_places(None), [MusicPlace::Saved, MusicPlace::Playlists, MusicPlace::Songs]);
    assert_eq!(music_places(Some(MusicService::Spotify)), [MusicPlace::Saved]);
    assert_eq!(music_places(Some(MusicService::AppleMusic)), [MusicPlace::Playlists, MusicPlace::Songs]);
}

#[test]
fn a_link_is_kept_once_with_its_newest_title() {
    let music = |uri: &str, title: &str| SavedMusic { uri: uri.into(), title: title.into(), cover: String::new() };
    let saved = keep_music(music("b", "New"), vec![music("a", "One"), music("b", "Old")]);
    assert_eq!(saved, [music("b", "New"), music("a", "One")]);
}

#[test]
fn typing_filters_titles_without_case_or_accents() {
    let titles = ["Gym".to_owned(), "Música para dormir".into()];
    assert_eq!([matching_titles("MUSICA", &titles), matching_titles(" ", &titles), matching_titles("jazz", &titles)], [vec![1], vec![0, 1], vec![]]);
}
