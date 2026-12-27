//! What a sentence says for certain: orders written word for word, its moments, its amounts and its separate requests.
use super::grammar::service_in;
use super::lexicon::{Grammar, examples, lexicon, loose_examples};
use super::steps::has_title;
use super::{Slots, contains_phrase, first_time, joined, title_from, tokenize, tools::after, written};
use crate::{AwakeSpan, Browser, Command, MusicService, Repeat, SystemTool, When, interpret};
use jiff::ZonedDateTime;
use std::{cmp::Reverse, collections::HashSet, sync::LazyLock};

/// Facts that a model must not make up.
#[derive(Debug, Default)]
pub(crate) struct Said {
    pub(crate) when: Option<When>,
    pub(crate) repeats: Option<Repeat>,
    pub(crate) minutes: Option<i64>,
    /// Numbers written with digits.
    pub(crate) numbers: Vec<u32>,
}

/// Sentences that mean one thing, word for word.
static ORDERS: LazyLock<HashSet<String>> = LazyLock::new(|| {
    let phrases = lexicon().grammars.iter().flat_map(Grammar::orders).map(str::to_owned);
    phrases.chain(examples().iter().map(|say| plain(say))).collect()
});

/// First words of the requests people write, to tell "and play jazz" from "and milk".
static STARTS: LazyLock<HashSet<String>> = LazyLock::new(|| {
    let first = |text: String| plain(&text).split(' ').next().unwrap_or_default().to_owned();
    let loose = loose_examples().into_iter().map(|(say, _)| say);
    examples().into_iter().chain(loose).map(first).filter(|word| word.chars().count() > 2).collect()
});

/// The text as it is compared: lower case, without accents or signs.
pub(crate) fn plain(text: &str) -> String {
    joined(&tokenize(text))
}

/// Whether nobody has to think about a sentence: it is an order word for word, a calculation or a question about Kaleido.
pub fn is_plain_order(text: &str, now: &ZonedDateTime) -> bool {
    requests(text, now).iter().all(|request| match interpret(request, now) {
        Command::Unknown | Command::Incomplete { .. } => false,
        Command::Show { .. } | Command::Count { .. } | Command::Help | Command::AskAboutClipboard => true,
        _ => ORDERS.contains(&without_courtesy(request)),
    })
}

fn without_courtesy(text: &str) -> String {
    let polite = &lexicon().requests.polite;
    let mut tokens = tokenize(text);
    while let Some(rest) = after(&tokens, polite).filter(|rest| rest.len() < tokens.len()) {
        tokens = rest;
    }
    while let Some(count) = polite.end(&tokens.iter().map(|token| token.norm.as_str()).collect::<Vec<_>>()).filter(|count| *count > 0) {
        tokens.truncate(tokens.len() - count);
    }
    joined(&tokens)
}

/// The requests in a sentence, in order and in the user's words. "Bread and milk" stays whole.
pub(crate) fn requests(text: &str, now: &ZonedDateTime) -> Vec<String> {
    let starts = |words: &str| tokenize(words).first().is_some_and(|token| STARTS.contains(&token.norm));
    let can_follow = |words: &str| starts(words) && !has_title(&interpret(words, now));
    let mut cuts: Vec<(usize, usize)> = Vec::new();
    for (start, end) in super::steps::pieces(text) {
        match cuts.last_mut() {
            // A comma alone often joins a request and its reason: "it is slow, what is going on".
            Some(last) if !text[last.1..start].contains(char::is_alphanumeric) && literal(&text[last.0..last.1], now).is_none() => last.1 = end,
            Some(last) if !(can_follow(&text[last.0..last.1]) && starts(&text[start..end])) => last.1 = end,
            _ => cuts.push((start, end)),
        }
    }
    let found: Vec<_> = cuts.into_iter().map(|(start, end)| text[start..end].to_owned()).collect();
    if (2..=super::steps::MOST_STEPS).contains(&found.len()) { found } else { vec![text.trim().to_owned()] }
}

/// Reads the moments and amounts of a sentence in the language that finds the most.
pub(crate) fn said(text: &str, now: &ZonedDateTime) -> Said {
    let (slots, grammar) = best_slots(text, now);
    let words = tokenize(text);
    let norms: Vec<_> = words.iter().map(|token| token.norm.as_str()).collect();
    let length = (0..norms.len()).find_map(|at| grammar.length(&norms[at..])).map(|(minutes, _)| minutes);
    Said {
        when: first_time(&slots, now),
        minutes: slots.duration.or(slots.offset_minutes).or(length),
        numbers: norms.iter().filter_map(|word| word.trim_end_matches('%').parse().ok()).collect(),
        repeats: slots.repeats,
    }
}

/// A title without its moment and without the words that only ask.
pub(crate) fn title(text: &str, is_event: bool, now: &ZonedDateTime) -> String {
    let (_, grammar) = best_slots(text, now);
    let mut tokens = tokenize(text);
    grammar.extract(&mut tokens, now);
    title_from(tokens, if is_event { &grammar.event.leading } else { &grammar.reminder.leading }, &grammar.trailing)
}

fn best_slots(text: &str, now: &ZonedDateTime) -> (Slots, &'static Grammar) {
    let read = |grammar: &'static Grammar| {
        let mut tokens = tokenize(text);
        let before = tokens.len();
        let slots = grammar.extract(&mut tokens, now);
        (Reverse((before - tokens.len(), grammar.score(text))), slots, grammar)
    };
    let mut readings: Vec<_> = lexicon().grammars.iter().map(read).collect();
    readings.sort_by_key(|(rank, ..)| *rank);
    let (_, slots, grammar) = readings.swap_remove(0);
    (slots, grammar)
}

/// How long to stay awake: a length, a time of the day, or until told otherwise.
pub(crate) fn awake_span(said: &Said, now: &ZonedDateTime) -> AwakeSpan {
    match (said.minutes, said.when) {
        (Some(minutes), _) => AwakeSpan::Minutes(minutes.clamp(1, 7 * 24 * 60) as u32),
        (None, Some(when)) if when.has_time => {
            let at = when.at.to_zoned_datetime(now.time_zone().clone());
            AwakeSpan::UntilMinute(at.hour() as u16 * 60 + at.minute() as u16)
        }
        _ => AwakeSpan::Indefinite,
    }
}

/// What the literal reader makes of a sentence, when it lacks nothing.
pub(crate) fn literal(text: &str, now: &ZonedDateTime) -> Option<Command> {
    Some(interpret(text, now)).filter(|command| !matches!(command, Command::Unknown | Command::Incomplete { .. }))
}

/// The user's own words behind a value that a model copied, which may have changed their form. None when it made them up.
pub(crate) fn quote(value: &str, text: &str) -> Option<String> {
    let said = tokenize(text);
    let (first, last) = span(value, &said)?;
    Some(written(&said[first..=last]))
}

fn span(value: &str, said: &[super::Token]) -> Option<(usize, usize)> {
    let head = |word: &str| word.chars().take(4).collect::<String>();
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
    while is_wanted(last + 1) {
        last += 1;
    }
    while first > 0 && is_wanted(first - 1) {
        first -= 1;
    }
    Some((first, last))
}

/// The body of a mail: what comes after "saying that", or what the model copied.
pub(crate) fn mail(value: &str, text: &str) -> Option<String> {
    let said = tokenize(text);
    let (leading, ending) = (&lexicon().requests.mail_leading, &lexicon().requests.ending);
    let start = said.iter().position(|token| leading.has(&token.norm)).map(|at| at + 1).filter(|at| *at < said.len());
    let start = start.or_else(|| span(value, &said).map(|(first, _)| first))?;
    Some(title_from(said[start..].to_vec(), leading, ending))
}

/// The note in a sentence: what the model copied, and what it left out after "that".
pub(crate) fn note(value: &str, text: &str) -> Option<String> {
    let said = tokenize(text);
    let (first, _) = span(value, &said)?;
    let leading = &lexicon().requests.note_leading;
    let start = (0..first).rev().find(|at| leading.has(&said[*at].norm)).map_or(first, |at| at + 1);
    Some(title_from(said[start..].to_vec(), leading, &lexicon().requests.ending))
}

/// The music app the user named.
pub(crate) fn service(text: &str) -> Option<MusicService> {
    service_in(&plain(text))
}

/// The browser the user named.
pub(crate) fn browser(text: &str) -> Option<Browser> {
    let text = plain(text);
    Browser::NAMES.iter().find(|(name, _)| contains_phrase(&text, name)).map(|(_, browser)| *browser)
}

/// A name without the word that asks for it nor "on Spotify" at its end. None when only "music" is left.
pub(crate) fn music_name(value: &str) -> Option<String> {
    let mut tokens = tokenize(value);
    let asks = {
        let norms: Vec<_> = tokens.iter().map(|token| token.norm.as_str()).collect();
        let named = lexicon().grammars.iter().filter_map(|grammar| grammar.music.named.start(&norms));
        named.chain(lexicon().requests.put.start(&norms)).max().unwrap_or(0)
    };
    tokens.drain(..asks);
    let norms: Vec<_> = tokens.iter().map(|token| token.norm.as_str()).collect();
    let app = match norms[..] {
        [.., "spotify"] => 1,
        [.., "apple", "music"] => 2,
        _ => 0,
    };
    if app > 0 {
        // The word before the app only joins it to the name.
        tokens.truncate(tokens.len().saturating_sub(app + 1));
    }
    let name = joined(&tokens);
    let is_anything = lexicon().grammars.iter().any(|grammar| grammar.music.anything.has(&name));
    (!name.is_empty() && !is_anything).then(|| written(&tokens))
}

/// Whether a name is a kind of app, such as "browser".
pub(crate) fn is_role(name: &str) -> bool {
    super::apps::role(name).is_some()
}

/// The literal reading of an app keeps every word, so a long name is a way of speaking.
pub(crate) fn is_roundabout(command: &Command) -> bool {
    let (name, most) = match command {
        Command::System { tool: SystemTool::OpenApp { name, role: None } | SystemTool::QuitApp { name, role: None } } => (name, 3),
        Command::SetAppVolume { name, .. } => (name, 1),
        _ => return false,
    };
    name.split_whitespace().count() > most
}
