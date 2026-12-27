//! Requests whose tool is known, to show a model the closest ones.
use super::{menu, way_of};
use crate::{interpret, parser::{evidence::plain, lexicon}};
use jiff::{Timestamp, tz::TimeZone};
use std::{cmp::Ordering, collections::{HashMap, HashSet}, sync::LazyLock};

const LETTERS: usize = 3;
/// More examples of one tool would push it.
const MOST_PER_WAY: usize = 3;

type Pieces = HashSet<String>;

struct Example {
    say: String,
    way: String,
    pieces: Pieces,
}

struct Bank {
    examples: Vec<Example>,
    /// How telling each piece is: rare ones weigh more.
    weights: HashMap<String, f64>,
}

static BANK: LazyLock<Bank> = LazyLock::new(|| {
    // Only the kind of command matters, so any moment will do.
    let now = Timestamp::UNIX_EPOCH.to_zoned_datetime(TimeZone::UTC);
    let known = lexicon::examples().into_iter().filter_map(|say| way_of(&interpret(&say, &now)).map(|way| (say, way.to_owned())));
    let examples: Vec<_> = known.chain(lexicon::loose_examples()).map(|(say, way)| Example { pieces: pieces(&say), say, way }).collect();
    let mut counts: HashMap<String, usize> = HashMap::new();
    for piece in examples.iter().flat_map(|example| &example.pieces) {
        *counts.entry(piece.clone()).or_default() += 1;
    }
    let all = (examples.len() + 1) as f64;
    let weights = counts.into_iter().map(|(piece, count)| (piece, (all / (1 + count) as f64).ln())).collect();
    Bank { examples, weights }
});

fn pieces(text: &str) -> Pieces {
    let letters: Vec<_> = format!(" {} ", plain(text)).chars().collect();
    letters.windows(LETTERS).map(|piece| piece.iter().collect()).collect()
}

impl Bank {
    fn weight<'a>(&self, pieces: impl Iterator<Item = &'a String>) -> f64 {
        let unseen = ((self.examples.len() + 1) as f64).ln();
        pieces.map(|piece| self.weights.get(piece).copied().unwrap_or(unseen)).sum()
    }
}

/// The closest requests and their tools, the best first.
pub(super) fn closest(request: &str, count: usize) -> Vec<(&'static str, &'static str)> {
    let bank = &*BANK;
    let asked = pieces(request);
    let size = bank.weight(asked.iter()).sqrt();
    let likeness = |example: &Example| bank.weight(asked.intersection(&example.pieces)) / (size * bank.weight(example.pieces.iter()).sqrt()).max(f64::EPSILON);
    let mut ranked: Vec<_> = bank.examples.iter().map(|example| (likeness(example), example)).collect();
    ranked.sort_by(|(one, _), (other, _)| other.partial_cmp(one).unwrap_or(Ordering::Equal));
    let mut used: HashMap<&str, usize> = HashMap::new();
    let mut is_new = |way: &'static str| {
        let used = used.entry(way).or_default();
        *used += 1;
        *used <= MOST_PER_WAY
    };
    ranked.into_iter().map(|(_, example)| (example.say.as_str(), example.way.as_str())).filter(|(_, way)| menu::find(way).is_some() && is_new(way)).take(count).collect()
}
