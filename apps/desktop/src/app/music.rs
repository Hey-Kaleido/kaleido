//! What plays, its words, the music the user keeps and the volume of each app.
use super::{App, fill, list, when, window::set_cover};
use crate::{calendar::countdown, platform::pretend, ports::{Named, PlayerOrder, Refusal}, ui::{LyricsPhase, MusicPanel, MusicState, PlayableRow, SoundApp, SoundOutput}};
use jiff::Timestamp;
use kaleido_application::{LyricsDesk, LyricsSource, LyricsState, MusicLookup, MusicLookupError, Outcome, VolumeDesk};
use kaleido_domain::{AppMatch, MediaKind, MediaReading, MusicAction, MusicPlace, MusicService, NowPlaying, SavedMusic, SongQuery, VolumeChange, keep_music, match_app, matching_titles, music_places, pick_title, spotify_uri};
use kaleido_lyrics::Lrclib;
use kaleido_music::SpotifyPages;
use slint::{ComponentHandle, Image, Model};
use std::{collections::{HashMap, HashSet}, rc::Rc};

const SKIP: f64 = 10.0;

/// What is known about the music.
#[derive(Default)]
pub struct Part {
    media: Option<NowPlaying>,
    is_reading: bool,
    scrub: Option<f64>,
    problem: Option<String>,
    arriving: i32,
    covers: HashMap<String, Image>,
    asked_covers: HashSet<String>,
    lyrics: LyricsDesk,
    shown_words: Option<LyricsState>,
    volumes: VolumeDesk,
    apps: Vec<Named>,
    outputs: Vec<Named>,
    output: Option<String>,
}

/// Ends the request that asked for a volume, with its problem.
type Ending = fn(&Rc<App>, Option<String>);

impl Part {
    /// What plays now.
    pub fn media(&self) -> Option<&NowPlaying> {
        self.media.as_ref()
    }

    /// Whether something sounds.
    pub fn is_playing(&self) -> bool {
        self.media.as_ref().is_some_and(|media| media.reading.is_playing)
    }

    /// Title and artist.
    pub fn song(&self) -> Option<String> {
        let reading = &self.media.as_ref().filter(|media| !media.reading.title.is_empty())?.reading;
        Some([&reading.title, &reading.artist].into_iter().filter(|text| !text.is_empty()).cloned().collect::<Vec<_>>().join(" · "))
    }

    fn position(&self) -> f64 {
        self.media.as_ref().map_or(0.0, |media| media.position_at(Timestamp::now().as_millisecond() as f64 / 1000.0))
    }
}

impl App {
    pub(super) fn connect_music(self: &Rc<Self>) {
        let state = self.window.global::<MusicState>();
        when!(self, state.on_played, |app| app.order(PlayerOrder::Toggle, None));
        when!(self, state.on_previous, |app| app.skip(-1.0));
        when!(self, state.on_next, |app| app.skip(1.0));
        when!(self, state.on_scrubbed, |app, to| { let length = app.length(); app.music.borrow_mut().scrub = Some(f64::from(to) * length); app.show_music() });
        when!(self, state.on_sought, |app| { let to = app.music.borrow_mut().scrub.take(); to.map(|to| app.order(PlayerOrder::Seek(to), None)) });
        when!(self, state.on_searched, |app| app.edit_query());
        when!(self, state.on_submitted, |app| app.play_first());
        when!(self, state.on_chosen, |app, uri| app.play(&uri));
        when!(self, state.on_removed, |app, uri| { app.prefer(|settings| settings.saved_music.retain(|music| music.uri != uri.as_str())); app.refresh() });
        when!(self, state.on_service_chosen, |app, _| { let words = app.query(); app.search_player(&words) });
        when!(self, state.on_output_chosen, |app, id| app.use_output(id.into()));
        when!(self, state.on_volume_changed, |app, id, percent| app.set_app_volume(id.into(), percent.clamp(0, 100) as u8, None));
        when!(self, state.on_lyrics_allowed, |app| { app.prefer(|settings| settings.shows_lyrics = true); app.follow_lyrics(); app.refresh() });
        when!(self, state.on_lyrics_retried, |app| { app.music.borrow_mut().lyrics.retry(); app.follow_lyrics(); app.refresh() });
        when!(self, state.on_line_chosen, |app, index| app.sing_from(index as usize));
        state.set_services(list(["Spotify".into()]));
    }

    fn query(&self) -> String {
        self.window.global::<MusicState>().get_query().trim().into()
    }

    fn length(&self) -> f64 {
        self.music.borrow().media.as_ref().map_or(0.0, |media| media.reading.duration)
    }

    /// Opens one of the panels below the player.
    pub fn show_panel(self: &Rc<Self>, panel: MusicPanel) {
        self.window.global::<MusicState>().set_panel(panel);
        self.show_page(kaleido_domain::Page::Music);
        self.tick_music();
    }

    pub(super) fn tick_music(self: &Rc<Self>) {
        self.read_player();
        self.follow_lyrics();
        self.find_covers();
        let shows_mixer = self.is_open() && self.window.global::<MusicState>().get_panel() == MusicPanel::Mixer;
        if shows_mixer || !self.music.borrow().volumes.volumes().is_empty() {
            self.read_mixer(|_| {});
        }
    }

    fn read_player(self: &Rc<Self>) {
        // A slow player is not asked twice.
        if std::mem::replace(&mut self.music.borrow_mut().is_reading, true) {
            return;
        }
        let player = self.system.player.clone();
        self.aside(move || player.read(), |app, reading| {
            app.music.borrow_mut().is_reading = false;
            app.hear_player(reading);
            app.refresh();
        });
    }

    fn hear_player(self: &Rc<Self>, reading: Option<MediaReading>) {
        let next = self.engine.borrow_mut().record_media(reading).cloned();
        let key = |media: &Option<NowPlaying>| media.as_ref().map(|media| (media.reading.title.clone(), media.reading.artist.clone(), media.reading.app_id.clone()));
        let is_new = key(&next) != key(&self.music.borrow().media);
        let is_there = next.is_some();
        self.music.borrow_mut().media = next;
        if !is_new {
            return;
        }
        self.music.borrow_mut().problem = None;
        self.follow_lyrics();
        set_cover(&self.window, Image::default());
        if is_there {
            let (player, song) = (self.system.player.clone(), key(&self.music.borrow().media));
            self.aside(move || player.cover(), move |app, cover| {
                // The song may have changed while its picture arrived.
                if key(&app.music.borrow().media) == song && let Some(cover) = cover.and_then(|data| Image::load_from_data(&data, None).ok()) {
                    set_cover(&app.window, cover);
                }
            });
        }
    }

    fn skip(self: &Rc<Self>, way: f64) {
        let is_web = self.music.borrow().media.as_ref().is_some_and(|media| media.kind == MediaKind::Browser);
        let order = if is_web { PlayerOrder::Seek((self.music.borrow().position() + way * SKIP).max(0.0)) } else { PlayerOrder::Do(if way > 0.0 { MusicAction::Next } else { MusicAction::Previous }) };
        self.order(order, None);
    }

    fn order(self: &Rc<Self>, order: PlayerOrder, service: Option<MusicService>) {
        let player = self.system.player.clone();
        self.aside(move || player.send(order, service), |app, result| {
            let problem = result.err().map(|refusal| app.explain(&refusal));
            app.music.borrow_mut().problem = problem;
            app.read_player();
            app.refresh();
        });
    }

    fn sing_from(self: &Rc<Self>, index: usize) {
        let at = match self.music.borrow().lyrics.state() {
            LyricsState::Found { lyrics } => lyrics.lines.get(index).map(|line| line.at),
            _ => None,
        };
        if let Some(at) = at {
            self.order(PlayerOrder::Seek(at), None);
        }
    }

    /// Searches the words only while the user looks at them and said yes.
    fn follow_lyrics(self: &Rc<Self>) {
        let is_wanted = self.is_open() && self.window.global::<MusicState>().get_panel() == MusicPanel::Lyrics && self.engine.borrow().settings().shows_lyrics;
        let media = self.music.borrow().media.clone();
        let is_due = self.music.borrow_mut().lyrics.follow(media.as_ref(), is_wanted, Timestamp::now());
        let Some((media, song)) = media.filter(|_| is_due).and_then(|media| { let song = SongQuery::new(&media)?; Some((media, song)) }) else { return };
        let pretends = self.system.pretends;
        self.later(async move { if pretends { Ok(Some(pretend::lyrics())) } else { Lrclib::default().find(&song).await } }, move |app, found| {
            // The user may have said no meanwhile.
            if app.engine.borrow().settings().shows_lyrics {
                let state = match found {
                    Ok(Some(lyrics)) => LyricsState::Found { lyrics },
                    Ok(None) => LyricsState::Missing,
                    Err(_) => LyricsState::Failed,
                };
                app.music.borrow_mut().lyrics.found(&media, state, Timestamp::now());
                app.refresh();
            }
        });
    }

    fn edit_query(self: &Rc<Self>) {
        self.music.borrow_mut().problem = None;
        let state = self.window.global::<MusicState>();
        if let Some(uri) = spotify_uri(&state.get_query()) {
            state.set_query("".into());
            self.music.borrow_mut().arriving += 1;
            let pages = async move { SpotifyPages::default().find(&uri).await };
            self.later(pages, |app, found| {
                app.music.borrow_mut().arriving -= 1;
                match found {
                    Ok(music) => app.prefer(|settings| settings.saved_music = keep_music(music, std::mem::take(&mut settings.saved_music))),
                    Err(error) => {
                        let text = if error == MusicLookupError::Missing { "Spotify does not show that link to everyone. Make it public and try again." } else { "Spotify did not answer. Try again in a moment." };
                        let text = app.words().say(text);
                        app.music.borrow_mut().problem = Some(text);
                    }
                }
                app.find_covers();
                app.refresh();
            });
        }
        self.refresh();
    }

    fn find_covers(self: &Rc<Self>) {
        let saved = self.engine.borrow().settings().saved_music.clone();
        for music in saved.into_iter().filter(|music| !music.cover.is_empty()) {
            if self.system.pretends || !self.music.borrow_mut().asked_covers.insert(music.uri.clone()) {
                continue;
            }
            self.later(async move { SpotifyPages::default().picture(&music.cover).await }, move |app, data| {
                if let Some(cover) = data.and_then(|data| Image::load_from_data(&data, None).ok()) {
                    app.music.borrow_mut().covers.insert(music.uri, cover);
                    app.refresh();
                }
            });
        }
    }

    /// What the user keeps, as long as it fits what is written.
    fn library(&self) -> Vec<SavedMusic> {
        let saved = self.engine.borrow().settings().saved_music.clone();
        let titles: Vec<_> = saved.iter().map(|music| music.title.clone()).collect();
        matching_titles(&self.query(), &titles).into_iter().map(|index| saved[index as usize].clone()).collect()
    }

    fn play_first(self: &Rc<Self>) {
        let words = self.query();
        if words.is_empty() {
            return;
        }
        match self.library().first() {
            Some(music) => self.play(&music.uri),
            None => self.search_player(&words),
        };
    }

    /// The player opens its own addresses.
    fn play(self: &Rc<Self>, uri: &str) -> bool {
        let is_open = self.open(uri);
        self.music.borrow_mut().problem = (!is_open).then(|| self.explain(&Refusal::NoPlayer));
        self.refresh();
        is_open
    }

    fn search_player(self: &Rc<Self>, words: &str) -> bool {
        self.play(&format!("spotify:search:{}", crate::features::escaped(words)))
    }

    /// Plays something by its name, from what the user keeps first.
    pub(super) fn play_named(self: &Rc<Self>, name: &str, service: Option<MusicService>) {
        let words = self.words();
        if service == Some(MusicService::AppleMusic) {
            return self.done(Outcome::Problem { text: words.say(crate::features::NOT_YET) });
        }
        let saved = self.engine.borrow().settings().saved_music.clone();
        let titles: Vec<_> = saved.iter().map(|music| music.title.clone()).collect();
        let known = music_places(service).contains(&MusicPlace::Saved).then(|| pick_title(name, &titles)).flatten();
        let is_open = match known {
            Some(index) => self.play(&saved[index as usize].uri),
            None => self.search_player(name),
        };
        if !is_open {
            return self.done(Outcome::Problem { text: words.say("Open a player first.") });
        }
        if known.is_none() {
            let text = words.fill("I searched for “%@” in %@. Choose what to play there.", &[name, "Spotify"]);
            self.tell(kaleido_application::AssistantEvent::Counted { text });
            return self.done(Outcome::Quiet);
        }
        self.done(Outcome::Done);
    }

    fn read_mixer(self: &Rc<Self>, then: impl FnOnce(&Rc<Self>) + 'static) {
        let sound = self.system.sound.clone();
        self.aside(move || (sound.apps(), sound.outputs(), sound.output()), |app, (playing, outputs, output)| {
            {
                let mut part = app.music.borrow_mut();
                let ids = |apps: &[Named]| apps.iter().map(|app| app.id.clone()).collect::<Vec<_>>();
                let silent = part.volumes.silent(&ids(&playing), &ids(&part.apps));
                let kept: Vec<_> = part.apps.iter().filter(|app| silent.contains(&app.id)).cloned().collect();
                part.apps = playing.into_iter().chain(kept).collect();
                part.apps.sort_by_key(|app| app.name.to_lowercase());
                (part.outputs, part.output) = (outputs, output);
            }
            then(app);
            app.refresh();
        });
    }

    fn use_output(self: &Rc<Self>, id: String) {
        let sound = self.system.sound.clone();
        self.aside(move || sound.use_output(&id), |app, result| {
            let problem = result.err().map(|refusal| app.explain(&refusal));
            app.music.borrow_mut().problem = problem;
            app.read_mixer(|_| {});
        });
    }

    /// Changes the volume of an app. While one change is on its way only the last one waits.
    pub(super) fn set_app_volume(self: &Rc<Self>, id: String, percent: u8, then: Option<Ending>) {
        self.music.borrow_mut().problem = None;
        let is_free = self.music.borrow_mut().volumes.set(id.clone(), percent);
        if is_free {
            self.make_volume(id, percent, then);
        }
        self.refresh();
    }

    fn make_volume(self: &Rc<Self>, id: String, percent: u8, then: Option<Ending>) {
        let (sound, app_id) = (self.system.sound.clone(), id.clone());
        self.aside(move || sound.set_app_level(&app_id, f64::from(percent) / 100.0), move |app, result| {
            let problem = result.err().map(|refusal| app.explain(&refusal));
            if let Some(problem) = problem.clone() {
                let mut part = app.music.borrow_mut();
                part.volumes.failed(&id);
                part.problem = Some(problem);
            } else {
                let next = app.music.borrow_mut().volumes.made(&id, percent);
                if let Some(percent) = next {
                    return app.make_volume(id, percent, then);
                }
            }
            app.refresh();
            if let Some(then) = then {
                then(app, problem);
            }
        });
    }

    pub(super) fn change_app_volume(self: &Rc<Self>, name: String, change: VolumeChange) {
        self.read_mixer(move |app| {
            let found = {
                let part = app.music.borrow();
                let names: Vec<_> = part.apps.iter().map(|app| vec![app.name.clone()]).collect();
                match match_app(&name, None, &names) {
                    AppMatch::App { index } => { let id = part.apps[index as usize].id.clone(); let now = part.volumes.volume(&id); Some((id, change.apply(now))) }
                    _ => None,
                }
            };
            match found {
                Some((id, percent)) => app.set_app_volume(id, percent, Some(|app, problem| app.ended(problem))),
                None => app.done(Outcome::Problem { text: app.words().fill("“%@” is not making sound now.", &[&name]) }),
            }
        });
    }

    pub(super) fn show_music(&self) {
        let state = self.window.global::<MusicState>();
        let saved = self.library();
        let mut part = self.music.borrow_mut();
        let engine = self.engine.borrow();
        state.set_has_media(part.media.is_some());
        state.set_is_playing(part.is_playing());
        state.set_problem(part.problem.clone().unwrap_or_default().into());
        state.set_can_read(part.media.as_ref().is_some_and(|media| SongQuery::new(media).is_some()));
        let position = part.scrub.unwrap_or_else(|| part.position());
        if let Some(media) = &part.media {
            let reading = &media.reading;
            state.set_title(reading.title.as_str().into());
            let app = app_name(&reading.app_id);
            state.set_subtitle([reading.artist.as_str(), &app].into_iter().filter(|text| !text.is_empty()).collect::<Vec<_>>().join(" · ").into());
            state.set_is_web(media.kind == MediaKind::Browser);
            state.set_has_length(reading.duration > 0.0);
            if reading.duration > 0.0 {
                state.set_fraction((position / reading.duration).clamp(0.0, 1.0) as f32);
                state.set_elapsed(countdown(position.max(0.0) as u64).into());
                state.set_remaining(format!("-{}", countdown((reading.duration - position).max(0.0) as u64)).into());
            }
        }
        state.set_arriving(part.arriving);
        let old = state.get_library();
        let rows: Vec<_> = saved.into_iter().map(|music| {
            // The same picture is the same row, so the list only changes when it must.
            let cover = part.covers.get(&music.uri).cloned().unwrap_or_default();
            PlayableRow { cover, uri: music.uri.into(), title: music.title.into(), subtitle: "Spotify".into() }
        }).collect();
        if old.row_count() != rows.len() || old.iter().zip(&rows).any(|(old, new)| old != *new) {
            fill!(state, get_library, set_library, rows);
        }
        fill!(state, get_outputs, set_outputs, part.outputs.iter().map(|place| SoundOutput { id: place.id.as_str().into(), name: place.name.as_str().into(), is_used: part.output.as_ref() == Some(&place.id) }).collect());
        fill!(state, get_apps, set_apps, part.apps.iter().map(|app| SoundApp { id: app.id.as_str().into(), name: app.name.as_str().into(), percent: part.volumes.volume(&app.id).into() }).collect());
        let words_state = part.lyrics.state().clone();
        state.set_phase(match &words_state {
            _ if !engine.settings().shows_lyrics => LyricsPhase::Off,
            LyricsState::Idle | LyricsState::Searching => LyricsPhase::Searching,
            LyricsState::Missing => LyricsPhase::Missing,
            LyricsState::Failed => LyricsPhase::Failed,
            LyricsState::Found { .. } => LyricsPhase::Found,
        });
        if let LyricsState::Found { lyrics } = &words_state {
            if part.shown_words.as_ref() != Some(&words_state) {
                state.set_lines(list(lyrics.lines.iter().map(|line| line.text.as_str().into())));
                state.set_is_timed(lyrics.is_timed);
            }
            state.set_line(lyrics.line_at(position).map_or(-1, |line| line as i32));
        }
        part.shown_words = Some(words_state);
    }
}

/// A name for the app that plays, from the identifier its system gives.
fn app_name(id: &str) -> String {
    let last = id.rsplit(['!', '\\', '/']).next().unwrap_or(id);
    let name = last.trim_end_matches(".exe").rsplit('.').find(|part| !part.starts_with("instance") && !part.eq_ignore_ascii_case("desktop")).unwrap_or(last);
    let mut letters = name.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn players_are_called_by_their_name() {
        assert_eq!(["Spotify.exe", "org.mpris.MediaPlayer2.spotify", "org.mpris.MediaPlayer2.firefox.instance_1_42", "SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"].map(app_name), ["Spotify", "Spotify", "Firefox", "Spotify"]);
    }
}
