//! The voice: natural packs that run on this computer, what they say and the music they interrupt.
use super::{App, fill};
use crate::{platform::load::bytes, ports::PlayerOrder, ui::{SettingsState, VoiceRow}, words::Words};
use kaleido_application::{VoiceError, VoiceMaker, VoicePackObserver};
use kaleido_domain::MusicAction;
use kaleido_voice::{NaturalVoice, SAMPLE_RATE, VoicePack, language_of, packs};
use std::{path::PathBuf, rc::Rc, sync::{Arc, atomic::{AtomicBool, AtomicU32, Ordering}}};

/// The same identifiers as in macOS: the settings are shared.
const PREFIX: &str = "kaleido";
const SPEEDS: [u8; 3] = [80, 100, 120];

/// Follows a download from another thread.
#[derive(Default)]
struct Progress {
    thousandths: AtomicU32,
    is_cancelled: AtomicBool,
}

impl VoicePackObserver for Progress {
    fn voice_progress(&self, fraction: f64) -> bool {
        self.thousandths.store((fraction * 1000.0) as u32, Ordering::Relaxed);
        !self.is_cancelled.load(Ordering::Relaxed)
    }
}

/// What is said and what arrives.
#[derive(Default)]
pub struct Part {
    /// Grows with each thing said, so an older one stops.
    turn: u64,
    is_speaking: bool,
    download: Option<(&'static str, Arc<Progress>)>,
    problem: Option<&'static str>,
    /// Packs whose files are all here.
    ready: Vec<&'static VoicePack>,
}

/// A pack and one of its speakers.
type Chosen = (&'static VoicePack, &'static str);

/// The chosen speaker when it knows the language, or else the first installed one that does.
fn choose(choice: &str, language: &str, ready: &[&'static VoicePack]) -> Option<Chosen> {
    let parts: Vec<_> = choice.split('/').collect();
    let fits = || ready.iter().copied().filter(|pack| pack.languages.iter().any(|known| known == language));
    let chosen = match parts[..] {
        [PREFIX, id, voice] => fits().find(|pack| pack.id == id).and_then(|pack| Some((pack, pack.voices.iter().find(|known| *known == voice)?.as_str()))),
        _ => None,
    };
    chosen.or_else(|| fits().next().and_then(|pack| Some((pack, pack.voices.first()?.as_str()))))
}

/// Every speaker that can be chosen, with its identifier.
fn choices(ready: &[&'static VoicePack]) -> Vec<(String, String)> {
    let one = |pack: &'static VoicePack, voice: &'static String| {
        let name = pack.name_of(voice);
        (format!("{PREFIX}/{}/{voice}", pack.id), if ready.len() > 1 { format!("{name} · {}", pack.name) } else { name.to_owned() })
    };
    ready.iter().copied().flat_map(|pack| pack.voices.iter().map(move |voice| (pack, voice))).map(|(pack, voice)| one(pack, voice)).collect()
}

impl App {
    fn voice_folder(&self) -> Option<PathBuf> {
        self.store.folder().map(|folder| folder.join("Voice"))
    }

    /// Looks for the voices that are installed.
    pub(super) fn find_voices(&self) {
        let is_ready = |pack: &&VoicePack| self.voice_folder().and_then(|folder| NaturalVoice::new(&pack.id, folder)).is_some_and(|voice| voice.is_ready());
        self.voice.borrow_mut().ready = packs().iter().filter(is_ready).collect();
    }

    /// Whether the user turned the voice on and there is one.
    pub(super) fn has_voice(&self) -> bool {
        self.engine.borrow().settings().speech.enabled && !self.voice.borrow().ready.is_empty()
    }

    /// Says an answer, or the short version of it, when the shared rules allow it.
    pub(super) fn say_answer(self: &Rc<Self>, text: String, by_voice: bool, is_whole: bool) {
        self.when_audible(move |app, is_muted| {
            let pieces = app.engine.borrow().spoken(&text, by_voice, is_whole, is_muted);
            let language = language_of(&text, app.words().code());
            app.say(pieces, language, |_, _| {});
        });
    }

    /// Counts out loud, showing each number. Writes them all with `otherwise` when nobody can hear them.
    pub(super) fn count_aloud(self: &Rc<Self>, numbers: Vec<u32>, each: impl Fn(&Rc<Self>, usize) + 'static, otherwise: impl FnOnce(&Rc<Self>) + 'static) {
        let language = language_of("", self.words().code());
        if !self.can_say_in(&language) {
            return otherwise(self);
        }
        self.when_audible(move |app, is_muted| {
            if app.engine.borrow().spoken("1", true, true, is_muted).is_empty() {
                return otherwise(app);
            }
            app.say(numbers.iter().map(u32::to_string).collect(), language, each);
        });
    }

    fn can_say_in(&self, language: &str) -> bool {
        choose(&self.engine.borrow().settings().speech.voice, language, &self.voice.borrow().ready).is_some()
    }

    fn when_audible(self: &Rc<Self>, then: impl FnOnce(&Rc<Self>, bool) + 'static) {
        if self.voice.borrow().ready.is_empty() {
            return then(self, true);
        }
        let sound = self.system.sound.clone();
        self.aside(move || sound.loudness().is_some_and(|now| now.is_muted), then);
    }

    /// Stops talking. False when nothing was being said.
    pub(super) fn hush(self: &Rc<Self>) -> bool {
        let was_speaking = {
            let mut part = self.voice.borrow_mut();
            part.turn += 1;
            std::mem::take(&mut part.is_speaking)
        };
        if was_speaking {
            self.system.speaker.stop();
        }
        was_speaking
    }

    /// Says each text after the previous one, pausing the music meanwhile.
    fn say(self: &Rc<Self>, texts: Vec<String>, language: String, each: impl Fn(&Rc<Self>, usize) + 'static) {
        let speech = self.engine.borrow().settings().speech.clone();
        let Some((pack, speaker)) = choose(&speech.voice, &language, &self.voice.borrow().ready) else { return };
        let Some(voice) = self.voice_folder().and_then(|folder| NaturalVoice::new(&pack.id, folder)).filter(|_| !texts.is_empty()) else { return };
        self.hush();
        let turn = {
            let mut part = self.voice.borrow_mut();
            part.is_speaking = true;
            part.turn
        };
        let pauses = self.music.borrow().is_playing();
        if pauses {
            self.order_music(MusicAction::Pause);
        }
        let (weak, output, runtime, speed) = (Rc::downgrade(self), self.system.speaker.clone(), self.runtime.handle().clone(), f32::from(speech.speed) / 100.0);
        let spawned = slint::spawn_local(async move {
            let make = |text: String| {
                let (voice, language) = (voice.clone(), language.clone());
                runtime.spawn_blocking(move || voice.say(&text, &language, speaker, speed))
            };
            let mut texts = texts.into_iter();
            // The next text is made while this one sounds, so there is no silence between them.
            let mut next = texts.next().map(&make);
            let mut index = 0;
            while let Some(work) = next.take() {
                let samples = work.await;
                let Some(app) = weak.upgrade().filter(|app| app.voice.borrow().turn == turn) else { break };
                let Ok(Ok(samples)) = samples else { break };
                next = texts.next().map(&make);
                each(&app, index);
                index += 1;
                drop(app);
                let output = output.clone();
                if !matches!(runtime.spawn_blocking(move || output.play(samples, SAMPLE_RATE)).await, Ok(Ok(()))) {
                    break;
                }
            }
            let Some(app) = weak.upgrade() else { return };
            if pauses {
                app.order_music(MusicAction::Play);
            }
            if app.voice.borrow().turn == turn {
                app.voice.borrow_mut().is_speaking = false;
            }
            app.refresh();
        });
        if let Err(error) = spawned {
            eprintln!("Kaleido could not talk: {error}");
        }
        self.refresh();
    }

    fn order_music(&self, action: MusicAction) {
        let player = self.system.player.clone();
        self.runtime.spawn_blocking(move || player.send(PlayerOrder::Do(action), None));
    }

    pub(super) fn connect_voice(self: &Rc<Self>, state: &SettingsState) {
        use super::when;
        when!(self, state.on_voice_picked, |app, index| {
            let voice = usize::try_from(index - 1).ok().and_then(|index| choices(&app.voice.borrow().ready).into_iter().nth(index)).map(|(id, _)| id);
            app.prefer(|settings| settings.speech.voice = voice.unwrap_or_default());
            app.refresh()
        });
        when!(self, state.on_speed_picked, |app, index| { app.prefer(|settings| settings.speech.speed = SPEEDS[index as usize]); app.refresh() });
        when!(self, state.on_voice_acted, |app, index| app.act_on_pack(index as usize));
        when!(self, state.on_voice_tried, |app| if !app.hush() {
            let words = app.words();
            app.say(vec![words.say("This is how I sound.")], language_of("", words.code()), |_, _| {});
        } else { app.refresh() });
    }

    /// Packs to show: a replaced one only for who has it.
    fn shown_packs(&self) -> Vec<&'static VoicePack> {
        let part = self.voice.borrow();
        packs().iter().filter(|pack| !pack.is_retired || part.ready.iter().any(|ready| ready.id == pack.id)).collect()
    }

    /// Downloads a pack, stops its download or erases it.
    fn act_on_pack(self: &Rc<Self>, index: usize) {
        let Some(pack) = self.shown_packs().get(index).copied() else { return };
        let Some(voice) = self.voice_folder().and_then(|folder| NaturalVoice::new(&pack.id, folder)) else { return };
        if let Some((_, progress)) = &self.voice.borrow().download {
            return progress.is_cancelled.store(true, Ordering::Relaxed);
        }
        self.voice.borrow_mut().problem = None;
        if self.voice.borrow().ready.iter().any(|ready| ready.id == pack.id) {
            self.hush();
            self.aside(move || voice.remove(), |app, result| app.end_pack(result));
        } else {
            let progress = Arc::new(Progress::default());
            self.voice.borrow_mut().download = Some((&pack.id, progress.clone()));
            self.later(async move { voice.download(&*progress).await }, |app, result| app.end_pack(result));
        }
        self.refresh();
    }

    fn end_pack(self: &Rc<Self>, result: Result<(), VoiceError>) {
        let problem = match result {
            Ok(()) | Err(VoiceError::Cancelled) => None,
            Err(VoiceError::Unreachable | VoiceError::NotReady) => Some("The voice could not be downloaded. Check your connection and try again."),
            Err(VoiceError::Damaged) => Some("The download arrived damaged. Try again."),
            Err(VoiceError::NoRoom) => Some("The voice could not be saved or erased. Check the free space."),
        };
        let mut part = self.voice.borrow_mut();
        (part.download, part.problem) = (None, problem);
        drop(part);
        self.find_voices();
        self.refresh();
    }

    pub(super) fn write_voice(&self, state: &SettingsState, words: &Words) {
        let engine = self.engine.borrow();
        let (speech, part) = (&engine.settings().speech, self.voice.borrow());
        let choices = choices(&part.ready);
        state.set_speaks(speech.enabled);
        state.set_voice(choices.iter().position(|(id, _)| *id == speech.voice).map_or(0, |index| index as i32 + 1));
        fill!(state, get_voices, set_voices, [words.say("Automatic")].into_iter().chain(choices.into_iter().map(|(_, name)| name)).map(Into::into).collect());
        state.set_speed(SPEEDS.iter().position(|speed| *speed == speech.speed).map_or(1, |index| index as i32));
        state.set_can_speak(!part.ready.is_empty());
        state.set_is_speaking(part.is_speaking);
        state.set_voice_problem(part.problem.map(|problem| words.say(problem)).unwrap_or_default().into());
        let rows = packs().iter().filter(|pack| !pack.is_retired || part.ready.iter().any(|ready| ready.id == pack.id)).map(|pack| {
            let progress = part.download.as_ref().filter(|(id, _)| *id == pack.id).map(|(_, progress)| progress.thousandths.load(Ordering::Relaxed));
            let is_installed = part.ready.iter().any(|ready| ready.id == pack.id);
            VoiceRow {
                title: words.fill("%@, by %@", &[&pack.name, &pack.author]).into(),
                license: pack.license_url.as_str().into(),
                action: match (progress, is_installed) {
                    (Some(_), _) => words.say("Cancel"),
                    (None, true) => words.say("Delete"),
                    (None, false) => words.fill("Download (%@)", &[&bytes(pack.size())]),
                }.into(),
                is_loading: progress.is_some(),
                progress: progress.unwrap_or_default() as f32 / 1000.0,
                is_enabled: progress.is_some() || part.download.is_none(),
            }
        });
        fill!(state, get_voice_packs, set_voice_packs, rows.collect());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_voice_that_does_not_know_the_language_gives_its_place() {
        let all: Vec<_> = packs().iter().collect();
        let best = all[0];
        assert_eq!(choose(&format!("{PREFIX}/{}/M2", best.id), "es", &all), Some((best, "M2")));
        assert_eq!(choose("com.apple.voice.x", "es", &all), Some((best, best.voices[0].as_str())));
        assert_eq!(choose("", "xx", &all), None);
        assert_eq!(choose("", "es", &[]), None);
    }

    #[test]
    fn people_see_names_and_not_codes() {
        let one = [&packs()[0]];
        assert_eq!(choices(&one)[0], (format!("{PREFIX}/{}/F1", one[0].id), "Luna".into()));
        let two: Vec<_> = packs().iter().collect();
        assert!(choices(&two)[0].1.ends_with(&two[0].name));
    }
}
