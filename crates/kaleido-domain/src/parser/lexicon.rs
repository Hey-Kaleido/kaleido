//! What people say in each language, read once from `locale/languages`.
use super::{fold, joined, tokenize};
use crate::{AppRole, SearchPlace, Theme, WidgetKind};
use serde::{Deserialize, de::IgnoredAny};
use std::{collections::{BTreeMap, HashMap}, sync::LazyLock};

include!(concat!(env!("OUT_DIR"), "/packs.rs"));

/// The files of a language. Only its description is mandatory.
pub(super) struct Pack {
    code: &'static str,
    about: &'static str,
    commands: Option<&'static str>,
    examples: Option<&'static str>,
    loose: Option<&'static str>,
}

/// Ways to say one thing. Written as people type; compared as the parser reads.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(transparent)]
pub(crate) struct Phrases(Vec<String>);

impl Phrases {
    /// Whether the whole text is one of them.
    pub(crate) fn has(&self, text: &str) -> bool {
        self.0.iter().any(|phrase| phrase == text)
    }

    /// Whether one is somewhere in the text, between spaces.
    pub(crate) fn within(&self, text: &str) -> bool {
        self.longest_within(text) > 0
    }

    /// Words of the longest one somewhere in the text.
    pub(crate) fn longest_within(&self, text: &str) -> usize {
        self.0.iter().filter(|phrase| super::contains_phrase(text, phrase)).map(|phrase| phrase.split(' ').count()).max().unwrap_or(0)
    }

    /// Words of the longest one that starts a sentence. An empty phrase starts them all.
    pub(crate) fn start(&self, words: &[&str]) -> Option<usize> {
        self.0.iter().filter_map(|phrase| starts(phrase, words)).max()
    }

    /// Words of the longest one that ends a sentence.
    pub(crate) fn end(&self, words: &[&str]) -> Option<usize> {
        let ends = |phrase: &String| {
            let count = phrase.split(' ').count();
            (words.len() >= count && phrase.split(' ').eq(words[words.len() - count..].iter().copied())).then_some(count)
        };
        self.0.iter().filter_map(ends).max()
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(String::as_str)
    }

    fn normalize(&mut self) {
        for phrase in &mut self.0 {
            *phrase = normal(phrase);
        }
    }
}

fn starts(phrase: &str, words: &[&str]) -> Option<usize> {
    let count = phrase.split(' ').filter(|word| !word.is_empty()).count();
    (words.len() >= count && phrase.split(' ').filter(|word| !word.is_empty()).eq(words[..count].iter().copied())).then_some(count)
}

/// Keeps the braces of a date and the percent sign, which are not words.
fn normal(phrase: &str) -> String {
    if phrase.contains(['{', '%']) {
        return phrase.split_whitespace().map(fold).collect::<Vec<_>>().join(" ");
    }
    joined(&tokenize(phrase))
}

/// Phrases with a value.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(transparent)]
pub(super) struct Values(HashMap<String, i64>);

impl Values {
    /// The longest phrase that starts a sentence: its value and its words.
    pub(super) fn start(&self, words: &[&str]) -> Option<(i64, usize)> {
        self.0.iter().filter_map(|(phrase, value)| Some((*value, starts(phrase, words)?))).max_by_key(|(_, count)| *count)
    }

    pub(super) fn get(&self, word: &str) -> Option<i64> {
        self.0.get(word).copied()
    }

    fn normalize(&mut self) {
        self.0 = self.0.drain().map(|(phrase, value)| (normal(&phrase), value)).collect();
    }
}

/// Declares a section where every field is mandatory, can be normalized and, when asked, merged with other languages.
macro_rules! section {
    ($(#[$doc:meta])* $name:ident { $($field:ident: $kind:ty),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Deserialize)]
        #[serde(deny_unknown_fields)]
        pub(crate) struct $name { $(pub(super) $field: $kind),* }

        impl $name {
            fn normalize(&mut self) { $(self.$field.normalize();)* }
        }
    };
    (merged $(#[$doc:meta])* $name:ident { $($field:ident),* $(,)? }) => {
        section!($(#[$doc])* $name { $($field: Phrases),* });

        impl $name {
            fn merge(&mut self, other: &Self) { $(self.$field.0.extend(other.$field.0.iter().cloned());)* }
        }
    };
}

section!(Asking { ask: Phrases, leading: Phrases });
section!(Event { ask: Phrases, leading: Phrases, nouns: Phrases });
section!(Timer { nouns: Phrases, cancel: Phrases });
section!(Awake { start: Phrases, stop: Phrases, until: Phrases });
section!(Music { named: Phrases, anything: Phrases, shuffle: Phrases, in_order: Phrases, repeat: Phrases, play_once: Phrases, favorite: Phrases, name_song: Phrases,
    play: Phrases, play_alone: Phrases, pause: Phrases, next: Phrases, previous: Phrases });
section!(Numbers { words: Values, one: Phrases, link: Phrases, ordinal_endings: Endings });
section!(Lengths {
    minute: Phrases, hour: Phrases, day: Phrases, week: Phrases, whole: Values, after_hours: Values, from_now: Phrases, lasting: Phrases,
});
section!(BareParts { morning: Phrases, afternoon: Phrases, night: Phrases });
section!(Parts { morning: Phrases, afternoon: Phrases, night: Phrases, after_day: BareParts });
section!(Clock {
    lead: Phrases, weak_lead: Phrases, whole: Values, before: Values, after: Values, link: Phrases, hour_words: Phrases, sharp: Phrases,
});
section!(Days {
    today: Phrases, tomorrow: Phrases, after_tomorrow: Phrases, lead: Phrases, after_weekday: Phrases, weekdays: Names<7>, months: Names<12>,
    dates: Phrases,
});
section!(Repeats {
    daily: Phrases, weekdays: Phrases, weekly: Phrases, monthly: Phrases, parts: BareParts, every: Phrases, on: Phrases, and: Phrases, many: Names<7>,
});
section!(merged Requests {
    polite, articles, ending, agenda, help, copied, clips, clips_question, microphone, wifi, bluetooth, turn_on, turn_off, call, leave_call, deafen,
    undeafen, load, listen, battery, storage, dark, light, screen_off, screenshot, mute, unmute, screen, record, stop_recording, read_screen,
    pick_color, go_live, end_stream, lyrics, volume, up, down, maximum, shortcut, note, note_leading, mail, mail_leading, route, files, search, open,
    want, quit, place_link, mixer, put, put_up, put_down, softer, louder, r#move, of_volume, percent, level_link, generic_sound, chat, theme, hide,
    controls, weather, wallpaper, widget, remove, mentions, count, count_from, count_to, million, then, browser_link, new_tab,
    private_window, close_tab, reload, page_back, page_forward, find_tab, copy_address,
});
section!(merged Math { ask, plus, minus, times, divided, percent_of, to, degrees });
section!(merged Units { km, m, cm, mm, mi, yd, ft, r#in, kg, g, lb, oz, l, ml, gal, celsius, fahrenheit });

/// Endings of ordinals. They are not words, so they stay as written.
#[derive(Debug, Clone, Deserialize)]
#[serde(transparent)]
pub(super) struct Endings(Vec<String>);

impl Endings {
    pub(super) fn strip<'a>(&self, word: &'a str) -> &'a str {
        self.0.iter().find_map(|ending| word.strip_suffix(ending.as_str())).unwrap_or(word)
    }

    fn normalize(&mut self) {}
}

/// Names of a fixed list, such as the days of the week.
#[derive(Debug, Clone, Deserialize)]
#[serde(transparent)]
pub(super) struct Names<const COUNT: usize>(#[serde(deserialize_with = "names")] Vec<Phrases>);

fn names<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Vec<Phrases>, D::Error> {
    Vec::<Phrases>::deserialize(input)
}

impl<const COUNT: usize> Names<COUNT> {
    /// Position of the name that starts a sentence, and its words.
    pub(super) fn start(&self, words: &[&str]) -> Option<(usize, usize)> {
        self.0.iter().enumerate().filter_map(|(index, names)| Some((index, names.start(words)?))).max_by_key(|(_, count)| *count)
    }

    fn normalize(&mut self) {
        assert_eq!(self.0.len(), COUNT, "a list of names is incomplete");
        self.0.iter_mut().for_each(Phrases::normalize);
    }
}

/// How one language talks about time, reminders and events.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Grammar {
    pub(super) common: Phrases,
    /// Read apart, in `ELISIONS`.
    #[serde(rename = "elisions")]
    _elisions: IgnoredAny,
    pub(super) trailing: Phrases,
    pub(super) show_day: Phrases,
    pub(super) reminder: Asking,
    pub(super) event: Event,
    pub(super) timer: Timer,
    pub(super) awake: Awake,
    pub(super) music: Music,
    pub(super) numbers: Numbers,
    pub(super) lengths: Lengths,
    pub(super) parts: Parts,
    pub(super) clock: Clock,
    pub(super) days: Days,
    pub(super) repeats: Repeats,
    pub(super) requests: Requests,
    themes: HashMap<Theme, Phrases>,
    widgets: HashMap<WidgetKind, Phrases>,
    places: HashMap<SearchPlace, Phrases>,
    apps: Apps,
    math: Math,
    units: Units,
}

#[derive(Debug, Clone, Deserialize)]
struct Apps {
    around: Phrases,
    #[serde(flatten)]
    roles: HashMap<AppRole, Phrases>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct About {
    name: String,
    rank: u32,
    draft: bool,
}

/// A language of the interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Language {
    /// Its code, such as "es" or "zh-Hans".
    pub code: String,
    /// Its own name for itself.
    pub name: String,
    /// Whether nobody who speaks it has read it yet.
    pub is_draft: bool,
    /// Whether requests can be written in it.
    pub has_commands: bool,
}

/// Names of things, longest first so that "app store" wins over "store".
#[derive(Debug, Clone)]
pub(crate) struct Named<T>(Vec<(String, T)>);

impl<T: Copy> Named<T> {
    fn new<'a>(maps: impl Iterator<Item = &'a HashMap<T, Phrases>>) -> Self
    where
        T: 'a,
    {
        let mut all: Vec<_> = maps.flatten().flat_map(|(thing, names)| names.0.iter().map(|name| (normal(name), *thing))).collect();
        all.sort_by(|(one, _), (other, _)| other.len().cmp(&one.len()).then_with(|| one.cmp(other)));
        Self(all)
    }

    /// The thing with exactly this name.
    pub(crate) fn exact(&self, text: &str) -> Option<T> {
        self.0.iter().find(|(name, _)| name == text).map(|(_, thing)| *thing)
    }

    /// The thing with the longest name somewhere in the text.
    pub(crate) fn within(&self, text: &str) -> Option<T> {
        self.0.iter().find(|(name, _)| super::contains_phrase(text, name)).map(|(_, thing)| *thing)
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (&str, T)> {
        self.0.iter().map(|(name, thing)| (name.as_str(), *thing))
    }
}

/// Every language together. A request for the computer is understood in any of them.
pub(crate) struct Lexicon {
    /// In the order they are tried.
    pub(super) grammars: Vec<Grammar>,
    pub(super) requests: Requests,
    pub(super) math: Math,
    pub(super) units: Units,
    pub(super) themes: Named<Theme>,
    pub(super) widgets: Named<WidgetKind>,
    pub(super) places: Named<SearchPlace>,
    pub(crate) roles: Named<AppRole>,
    pub(super) around_apps: Phrases,
}

/// Letters that join the next word with an apostrophe, in any language. Read apart because reading words needs them.
static ELISIONS: LazyLock<Vec<String>> = LazyLock::new(|| {
    #[derive(Deserialize)]
    struct Only {
        elisions: Vec<String>,
    }
    let read = |pack: &Pack| pack.commands.map(|commands| toml::from_str::<Only>(commands).unwrap_or_else(|error| panic!("{}: {error}", pack.code)).elisions);
    PACKS.iter().filter_map(read).flatten().collect()
});

static LEXICON: LazyLock<Lexicon> = LazyLock::new(|| {
    let mut ranked: Vec<_> = PACKS.iter().filter_map(|pack| Some((read_about(pack).rank, read_commands(pack.code, pack.commands?)))).collect();
    ranked.sort_by_key(|(rank, _)| *rank);
    let all: Vec<_> = ranked.into_iter().map(|(_, grammar)| grammar).collect();
    let grammars = || all.iter();
    let first = &all[0];
    let (mut requests, mut math, mut units, mut around_apps) =
        (first.requests.clone(), first.math.clone(), first.units.clone(), first.apps.around.clone());
    for grammar in grammars().skip(1) {
        requests.merge(&grammar.requests);
        math.merge(&grammar.math);
        units.merge(&grammar.units);
        around_apps.0.extend(grammar.apps.around.0.iter().cloned());
    }
    around_apps.normalize();
    Lexicon {
        requests,
        math,
        units,
        around_apps,
        themes: Named::new(grammars().map(|grammar| &grammar.themes)),
        widgets: Named::new(grammars().map(|grammar| &grammar.widgets)),
        places: Named::new(grammars().map(|grammar| &grammar.places)),
        roles: Named::new(grammars().map(|grammar| &grammar.apps.roles)),
        grammars: all,
    }
});

/// The files are part of the program, so a mistake in them is a mistake in the program and the tests find it.
fn read_about(pack: &Pack) -> About {
    toml::from_str(pack.about).unwrap_or_else(|error| panic!("{}/language.toml: {error}", pack.code))
}

fn read_commands(code: &str, commands: &str) -> Grammar {
    let mut grammar: Grammar = toml::from_str(commands).unwrap_or_else(|error| panic!("{code}/commands.toml: {error}"));
    grammar.normalize();
    grammar
}

impl Grammar {
    /// Phrases that are a whole order by themselves.
    pub(super) fn orders(&self) -> impl Iterator<Item = &str> {
        let (say, music) = (&self.requests, &self.music);
        [
            &self.show_day, &self.awake.start, &self.awake.stop, &music.shuffle, &music.in_order, &music.repeat, &music.play_once, &music.favorite,
            &music.name_song, &music.play_alone, &music.pause, &music.next, &music.previous, &say.help, &say.clips, &say.leave_call, &say.deafen, &say.undeafen,
            &say.load, &say.battery, &say.storage, &say.dark, &say.light, &say.screen_off, &say.screenshot, &say.mute, &say.unmute, &say.stop_recording,
            &say.read_screen, &say.pick_color, &say.go_live, &say.end_stream, &say.lyrics, &say.mixer, &say.new_tab, &say.private_window, &say.close_tab,
            &say.reload, &say.page_back, &say.page_forward, &say.copy_address,
        ]
        .into_iter()
        .flat_map(Phrases::iter)
    }

    fn normalize(&mut self) {
        [&mut self.common, &mut self.trailing, &mut self.show_day].into_iter().for_each(Phrases::normalize);
        self.reminder.normalize();
        self.event.normalize();
        self.timer.normalize();
        self.awake.normalize();
        self.music.normalize();
        self.numbers.normalize();
        self.lengths.normalize();
        self.parts.normalize();
        self.clock.normalize();
        self.days.normalize();
        self.repeats.normalize();
        self.requests.normalize();
        self.math.normalize();
        self.units.normalize();
    }
}

/// Every language, read the first time it is needed.
pub(crate) fn lexicon() -> &'static Lexicon {
    &LEXICON
}

/// The sentence of every `examples.toml`.
pub(crate) fn examples() -> Vec<String> {
    #[derive(Deserialize)]
    struct File {
        example: Vec<Example>,
    }
    #[derive(Deserialize)]
    struct Example {
        say: String,
    }
    let read = |pack: &Pack| pack.examples.map(|text| toml::from_str::<File>(text).unwrap_or_else(|error| panic!("{}/examples.toml: {error}", pack.code)).example);
    PACKS.iter().filter_map(read).flatten().map(|example| example.say).collect()
}

/// Every loose way to ask, with the tool that gives its result.
pub(crate) fn loose_examples() -> Vec<(String, String)> {
    let read = |pack: &Pack| pack.loose.map(|text| toml::from_str::<BTreeMap<String, Vec<String>>>(text).unwrap_or_else(|error| panic!("{}/loose.toml: {error}", pack.code)));
    PACKS.iter().filter_map(read).flatten().flat_map(|(tool, ways)| ways.into_iter().map(move |way| (way, tool.clone()))).collect()
}

/// Splits "l'heure" after its apostrophe, but not "don't".
pub(super) fn elided(word: &str) -> Option<(&str, &str)> {
    let at = word.find(['\'', '’'])?;
    let mut rest = word[at..].chars();
    rest.next();
    let (head, tail) = (&word[..at], rest.as_str());
    (tail.starts_with(char::is_alphanumeric) && ELISIONS.iter().any(|elision| head.eq_ignore_ascii_case(elision))).then(|| word.split_at(word.len() - tail.len()))
}

/// Languages of the interface by rank, which is also the order in which their commands are tried.
pub fn languages() -> Vec<Language> {
    let read = |pack: &Pack| {
        let about = read_about(pack);
        (about.rank, Language { code: pack.code.into(), name: about.name, is_draft: about.draft, has_commands: pack.commands.is_some() })
    };
    let mut all: Vec<_> = PACKS.iter().map(read).collect();
    all.sort_by_key(|(rank, _)| *rank);
    all.into_iter().map(|(_, language)| language).collect()
}
