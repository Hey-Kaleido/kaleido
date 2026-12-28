//! Finds in a sentence the words that a model copied, which may have changed their form.
use crate::catalog::NONE;
use crate::parser::{Token, tokenize, written};
use std::collections::HashSet;

/// Endings change more than beginnings: "tacos" and "taco" are the same word.
const BEGINNING: usize = 4;

/// Whether a model said that the user gave no value.
pub(super) fn is_none(value: &str) -> bool {
    let value = value.trim();
    value.is_empty() || value.eq_ignore_ascii_case(NONE)
}

/// The user's own words behind a value. None when they are not in the sentence.
pub(super) fn quote(value: &str, text: &str) -> Option<String> {
    let said = tokenize(text);
    let (first, last) = span(value, &said)?;
    Some(written(&said[first..=last]))
}

/// Whether the user said the name of a site. An address that a model made up may belong to anyone.
pub(super) fn names_site(address: &str, request: &str) -> bool {
    let host = address.split("://").last().unwrap_or(address).trim_start_matches("www.");
    let name = host.split(['.', '/']).next().unwrap_or_default().to_lowercase();
    !name.is_empty() && request.to_lowercase().split_whitespace().collect::<String>().contains(&name)
}

fn span(value: &str, said: &[Token]) -> Option<(usize, usize)> {
    let head = |word: &str| word.chars().take(BEGINNING).collect::<String>();
    let words: Vec<_> = tokenize(value).iter().map(|token| head(&token.norm)).collect();
    let known = words.iter().filter(|word| said.iter().any(|token| head(&token.norm) == **word)).count();
    if known == 0 || known * 2 < words.len() {
        return None;
    }
    // The shortest stretch of the sentence with every word that is in both.
    let wanted: HashSet<_> = said.iter().map(|token| head(&token.norm)).filter(|word| words.contains(word)).collect();
    let has_all = |first: usize, last: usize| wanted.iter().all(|word| said[first..=last].iter().any(|token| head(&token.norm) == *word));
    let stretches = (0..said.len()).filter_map(|first| (first..said.len()).find(|last| has_all(first, *last)).map(|last| (first, last)));
    let (mut first, mut last) = stretches.min_by_key(|(first, last)| last - first)?;
    // "José José" needs both.
    let is_wanted = |at: usize| said.get(at).is_some_and(|token| wanted.contains(&head(&token.norm)));
    while last - first + 1 < words.len() && is_wanted(last + 1) {
        last += 1;
    }
    while last - first + 1 < words.len() && first > 0 && is_wanted(first - 1) {
        first -= 1;
    }
    Some((first, last))
}
