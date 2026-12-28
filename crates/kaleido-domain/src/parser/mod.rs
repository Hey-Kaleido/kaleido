//! Deterministic command parser. Works offline on every platform.
pub(crate) mod apps;
mod browser;
pub(crate) mod calculator;
mod count;
mod desktop;
mod grammar;
pub(crate) mod lexicon;
mod panels;
pub(crate) mod steps;
pub(crate) mod tools;

use crate::{AwakeSpan, Command, MissingDetail, Repeat, When};
use jiff::{ToSpan, ZonedDateTime, civil::Date};
use lexicon::{Phrases, elided, lexicon};
use std::cmp::Reverse;
use unicode_normalization::UnicodeNormalization;

const DEFAULT_EVENT_MINUTES: i64 = 60;
const DEFAULT_REMINDER_HOUR: i8 = 9;

#[derive(Clone)]
pub(crate) struct Token {
    raw: String,
    pub(crate) norm: String,
}

#[derive(Clone, Copy, PartialEq)]
enum DayPart {
    Morning,
    Afternoon,
    Night,
}

#[derive(Clone, Copy)]
struct ClockTime {
    hour: i8,
    minute: i8,
    exact: bool,
}

#[derive(Default)]
struct Slots {
    offset_minutes: Option<i64>,
    day: Option<Date>,
    time: Option<ClockTime>,
    part: Option<DayPart>,
    duration: Option<i64>,
    repeats: Option<Repeat>,
}

const POMODORO_MINUTES: i64 = 25;

/// Turns a sentence in any language of `locale/languages` into a [`Command`]. Never fails: unclear input is [`Command::Unknown`].
pub fn interpret(input: &str, now: &ZonedDateTime) -> Command {
    if let Some(command) = tools::interpret(input) {
        return command;
    }
    let mut grammars: Vec<_> = lexicon().grammars.iter().map(|grammar| (grammar.score(input), grammar)).collect();
    // The sort is stable, so ties keep the order of the languages.
    grammars.sort_by_key(|(score, _)| Reverse(*score));
    grammars.into_iter().map(|(_, grammar)| grammar.interpret(input, now)).find(|command| *command != Command::Unknown).unwrap_or(Command::Unknown)
}

/// How many words of the sentence belong to a language's most common ones.
fn count_words(input: &str, common: &Phrases) -> usize {
    tokenize(input).iter().filter(|token| common.has(&token.norm)).count()
}

fn awake_span_from(slots: &Slots, until: bool, now: &ZonedDateTime) -> AwakeSpan {
    if let Some(minutes) = slots.duration.or(slots.offset_minutes) {
        return AwakeSpan::Minutes(minutes.clamp(1, 7 * 24 * 60) as u32);
    }
    match resolve(slots, now) {
        Some(when) if until && when.has_time => {
            let at = when.at.to_zoned_datetime(now.time_zone().clone());
            AwakeSpan::UntilMinute(at.hour() as u16 * 60 + at.minute() as u16)
        }
        _ => AwakeSpan::Indefinite,
    }
}

fn reminder_from(title: String, slots: &Slots, now: &ZonedDateTime) -> Command {
    if title.is_empty() {
        return Command::Incomplete { missing: MissingDetail::Title };
    }
    Command::CreateReminder { title, when: first_time(slots, now), repeats: slots.repeats.clone() }
}

fn event_from(title: String, slots: &Slots, now: &ZonedDateTime) -> Command {
    if title.is_empty() {
        return Command::Incomplete { missing: MissingDetail::Title };
    }
    let Some(start) = first_time(slots, now).filter(|when| when.has_time) else {
        return Command::Incomplete { missing: MissingDetail::Time };
    };
    match start.at.checked_add(slots.duration.unwrap_or(DEFAULT_EVENT_MINUTES).minutes()) {
        Ok(end) => Command::CreateEvent { title, start: start.at, end, repeats: slots.repeats.clone() },
        Err(_) => Command::Unknown,
    }
}

pub(crate) fn next_date(today: Date, day: i8, month: Option<i8>) -> Option<Date> {
    match month {
        Some(month) => (0..8)
            .filter_map(|y| Date::new(today.year() + y, month, day).ok())
            .find(|date| *date >= today),
        None => (0..12)
            .filter_map(|m| today.first_of_month().checked_add(m.months()).ok())
            .filter_map(|first| Date::new(first.year(), first.month(), day).ok())
            .find(|date| *date >= today),
    }
}

/// When it happens, or the first time when it repeats: today counts unless its hour is gone.
fn first_time(slots: &Slots, now: &ZonedDateTime) -> Option<When> {
    let when = resolve(slots, now);
    let Some(repeats) = &slots.repeats else { return when };
    let (mut at, has_time) = match when {
        Some(when) => (when.at.to_zoned_datetime(now.time_zone().clone()), when.has_time),
        None => (now.date().at(DEFAULT_REMINDER_HOUR, 0, 0, 0).to_zoned_datetime(now.time_zone().clone()).ok()?, false),
    };
    if has_time && at <= *now {
        let step = match repeats {
            Repeat::Daily | Repeat::Days { .. } => 1.day(),
            Repeat::Weekly => 1.week(),
            Repeat::Monthly => 1.month(),
        };
        at = at.checked_add(step).ok()?;
    }
    if let Repeat::Days { days } = repeats {
        at = (0..7).filter_map(|ahead| at.checked_add(ahead.days()).ok()).find(|at| days.contains(&(at.weekday().to_monday_one_offset() as u8)))?;
    }
    Some(When { at: at.timestamp(), has_time })
}

fn resolve(slots: &Slots, now: &ZonedDateTime) -> Option<When> {
    if let Some(minutes) = slots.offset_minutes {
        let mut at = now.checked_add(minutes.minutes()).ok()?;
        if let Some(time) = slots.time {
            at = at.date().at(hour_of(time, slots.part), time.minute, 0, 0).to_zoned_datetime(now.time_zone().clone()).ok()?;
        }
        return Some(When { at: at.timestamp(), has_time: true });
    }
    let at = |day: Date, hour: i8, minute: i8| day.at(hour, minute, 0, 0).to_zoned_datetime(now.time_zone().clone()).ok();
    let today = now.date();
    let Some(time) = slots.time else {
        if let Some(part) = slots.part {
            let hour = match part {
                DayPart::Morning => 9,
                DayPart::Afternoon => 16,
                DayPart::Night => 20,
            };
            let mut when = at(slots.day.unwrap_or(today), hour, 0)?;
            if slots.day.is_none() && when <= *now {
                when = at(today.tomorrow().ok()?, hour, 0)?;
            }
            return Some(When { at: when.timestamp(), has_time: true });
        }
        let when = at(slots.day?, DEFAULT_REMINDER_HOUR, 0)?;
        return Some(When { at: when.timestamp(), has_time: false });
    };

    let day = slots.day.unwrap_or(today);
    // An ambiguous "a las 4" today means the next 4 o'clock on the dial, but a habit keeps waking hours.
    if slots.repeats.is_none() && !time.exact && slots.part.is_none() && day == today {
        let base = time.hour % 12;
        for hour in [base, base + 12] {
            if let Some(when) = at(today, hour, time.minute).filter(|when| when > now) {
                return Some(When { at: when.timestamp(), has_time: true });
            }
        }
    }
    let mut when = at(day, hour_of(time, slots.part), time.minute)?;
    if slots.day.is_none() && when <= *now {
        when = at(today.tomorrow().ok()?, hour_of(time, slots.part), time.minute)?;
    }
    Some(When { at: when.timestamp(), has_time: true })
}

/// Picks AM or PM: an explicit part of the day wins, then waking hours.
fn hour_of(time: ClockTime, part: Option<DayPart>) -> i8 {
    if time.exact {
        return time.hour;
    }
    match part {
        Some(DayPart::Morning) => time.hour % 12,
        Some(DayPart::Night) if time.hour == 12 => 0,
        Some(_) => time.hour % 12 + 12,
        None if (1..=6).contains(&time.hour) => time.hour + 12,
        None => time.hour,
    }
}

pub(crate) fn tokenize(input: &str) -> Vec<Token> {
    let token = |raw: &str| {
        let mut norm = fold(raw);
        if matches!(norm.as_str(), "a.m" | "p.m") {
            norm.remove(1);
        }
        (!norm.is_empty()).then(|| Token { raw: raw.into(), norm })
    };
    input
        .split_whitespace()
        .flat_map(|word| {
            let word = word.trim_matches(|c: char| !c.is_alphanumeric());
            elided(word).map_or_else(|| vec![token(word)], |(head, tail)| vec![token(head), token(tail)])
        })
        .flatten()
        .collect()
}

pub(crate) fn fold(word: &str) -> String {
    word.to_lowercase().nfd().filter(|c| !('\u{300}'..='\u{36f}').contains(c) && !matches!(c, '\'' | '’')).nfc().collect()
}

fn contains_phrase(text: &str, phrase: &str) -> bool {
    format!(" {text} ").contains(&format!(" {phrase} "))
}

fn joined(tokens: &[Token]) -> String {
    tokens.iter().map(|token| token.norm.as_str()).collect::<Vec<_>>().join(" ")
}

/// The words as the user wrote them. Nothing goes after an apostrophe that joins two.
pub(crate) fn written(tokens: &[Token]) -> String {
    let mut text = String::new();
    for token in tokens {
        if !text.is_empty() && !text.ends_with(['\'', '’']) {
            text.push(' ');
        }
        text.push_str(&token.raw);
    }
    text
}

/// Strips filler from both ends and capitalizes what is left.
fn title_from(tokens: Vec<Token>, leading: &Phrases, trailing: &Phrases) -> String {
    let words = strip(&tokens, leading, trailing);
    let title = written(words);
    let mut chars = title.chars();
    chars.next().map(|first| first.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

/// The words between the phrases that start and end the sentence.
fn strip<'a>(tokens: &'a [Token], leading: &Phrases, trailing: &Phrases) -> &'a [Token] {
    let norms: Vec<_> = tokens.iter().map(|token| token.norm.as_str()).collect();
    let (mut start, mut end) = (0, norms.len());
    while let Some(count) = leading.start(&norms[start..end]).filter(|count| *count > 0) {
        start += count;
    }
    while let Some(count) = trailing.end(&norms[start..end]) {
        end -= count;
    }
    &tokens[start..end]
}

fn split_meridiem(word: &str) -> (&str, Option<bool>) {
    match (word.strip_suffix("am"), word.strip_suffix("pm")) {
        (Some(rest), _) if !rest.is_empty() => (rest, Some(false)),
        (_, Some(rest)) if !rest.is_empty() => (rest, Some(true)),
        _ => (word, None),
    }
}
