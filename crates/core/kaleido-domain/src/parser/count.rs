//! Requests to count out loud, in every language at once.
use super::lexicon::{Phrases, lexicon};
use super::tools::after;
use super::{Token, strip};
use crate::{Command, HIGHEST_COUNT};

const MILLION: u32 = 1_000_000;

/// Reads "count from 1 to 100" or "count to 10"; none when anything else is in the sentence.
pub(super) fn interpret(tokens: &[Token]) -> Option<Command> {
    let say = &lexicon().requests;
    let rest = after(tokens, &say.count)?;
    let rest = strip(&rest, &Phrases::default(), &say.ending);
    if let Some(to) = after(rest, &say.count_to).and_then(|to| number(&to)) {
        return Some(Command::Count { from: 1, to });
    }
    let rest = after(rest, &say.count_from).unwrap_or_else(|| rest.to_vec());
    (1..rest.len()).find_map(|end| {
        let to = after(&rest[end..], &say.count_to)?;
        Some(Command::Count { from: number(&rest[..end])?, to: number(&to)? })
    })
}

fn number(tokens: &[Token]) -> Option<u32> {
    let say = &lexicon().requests;
    let (tokens, unit) = match tokens.split_last() {
        Some((last, rest)) if say.million.has(&last.norm) => (rest, MILLION),
        _ => (tokens, 1),
    };
    let value = match tokens {
        [] if unit == MILLION => Some(1),
        [word] => lexicon().grammars.iter().find_map(|grammar| grammar.numbers.words.get(&word.norm)).and_then(|value| u32::try_from(value).ok()),
        _ => None,
    }
    .or_else(|| digits(tokens))?;
    value.checked_mul(unit).filter(|value| *value <= HIGHEST_COUNT)
}

/// Digits, alone or in groups of three as each country writes them.
fn digits(tokens: &[Token]) -> Option<u32> {
    let text = tokens.iter().map(|token| token.norm.as_str()).collect::<Vec<_>>().join(" ");
    let groups: Vec<_> = text.split([' ', '.', ',']).collect();
    let is_number = groups.iter().all(|group| !group.is_empty() && group.chars().all(|letter| letter.is_ascii_digit()));
    let is_grouped = groups.len() == 1 || groups[0].len() <= 3 && groups[1..].iter().all(|group| group.len() == 3);
    (is_number && is_grouped).then(|| groups.concat().parse().ok())?
}
