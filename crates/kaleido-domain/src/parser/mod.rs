//! Deterministic command parser. Works offline on every platform.
pub(crate) mod apps;
mod calculator;
mod desktop;
mod english;
mod panels;
mod spanish;
pub(crate) mod tools;

use crate::{AwakeSpan, Command, MissingDetail, When};
use jiff::{ToSpan, ZonedDateTime, civil::Date};

const DEFAULT_EVENT_MINUTES: i64 = 60;
const DEFAULT_REMINDER_HOUR: i8 = 9;

#[derive(Clone)]
struct Token {
    raw: String,
    norm: String,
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
}

const POMODORO_MINUTES: i64 = 25;

/// Turns a Spanish or English sentence into a [`Command`]. Never fails: unclear input is [`Command::Unknown`].
pub fn interpret(input: &str, now: &ZonedDateTime) -> Command {
    if let Some(command) = tools::interpret(input) {
        return command;
    }
    let sounds_english = english::score(input) > spanish::score(input);
    let (first, second) = if sounds_english {
        (english::interpret as fn(&str, &ZonedDateTime) -> Command, spanish::interpret as fn(&str, &ZonedDateTime) -> Command)
    } else {
        (spanish::interpret as _, english::interpret as _)
    };
    match first(input, now) {
        Command::Unknown => second(input, now),
        command => command,
    }
}

/// How many words of the sentence belong to a language's most common ones.
fn count_words(input: &str, common: &[&str]) -> usize {
    tokenize(input).iter().filter(|token| common.contains(&token.norm.as_str())).count()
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
    Command::CreateReminder { title, when: resolve(slots, now) }
}

fn event_from(title: String, slots: &Slots, now: &ZonedDateTime) -> Command {
    if title.is_empty() {
        return Command::Incomplete { missing: MissingDetail::Title };
    }
    let Some(start) = resolve(slots, now).filter(|when| when.has_time) else {
        return Command::Incomplete { missing: MissingDetail::Time };
    };
    match start.at.checked_add(slots.duration.unwrap_or(DEFAULT_EVENT_MINUTES).minutes()) {
        Ok(end) => Command::CreateEvent { title, start: start.at, end },
        Err(_) => Command::Unknown,
    }
}

fn next_date(today: Date, day: i8, month: Option<i8>) -> Option<Date> {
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
    // An ambiguous "a las 4" today means the next 4 o'clock on the dial.
    if !time.exact && slots.part.is_none() && day == today {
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

fn tokenize(input: &str) -> Vec<Token> {
    input
        .split_whitespace()
        .filter_map(|word| {
            let raw = word.trim_matches(|c: char| !c.is_alphanumeric()).to_string();
            let mut norm = fold(&raw);
            if matches!(norm.as_str(), "a.m" | "p.m") {
                norm.remove(1);
            }
            (!norm.is_empty()).then_some(Token { raw, norm })
        })
        .collect()
}

pub(crate) fn fold(word: &str) -> String {
    word.to_lowercase()
        .chars()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c) && !matches!(c, '\'' | '’'))
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

fn contains_phrase(text: &str, phrase: &str) -> bool {
    format!(" {text} ").contains(&format!(" {phrase} "))
}

fn drop_words(tokens: &mut Vec<Token>, words: &[&str]) {
    tokens.retain(|t| !words.contains(&t.norm.as_str()));
}

/// Strips filler from both ends and capitalizes what is left.
fn title_from(tokens: Vec<Token>, leading: &[&str], trailing: &[&str]) -> String {
    let mut words = &tokens[..];
    while words.first().is_some_and(|t| leading.contains(&t.norm.as_str())) {
        words = &words[1..];
    }
    while words.last().is_some_and(|t| trailing.contains(&t.norm.as_str())) {
        words = &words[..words.len() - 1];
    }
    let title = words.iter().map(|t| t.raw.as_str()).collect::<Vec<_>>().join(" ");
    let mut chars = title.chars();
    chars.next().map(|first| first.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

fn split_meridiem(word: &str) -> (&str, Option<bool>) {
    match (word.strip_suffix("am"), word.strip_suffix("pm")) {
        (Some(rest), _) if !rest.is_empty() => (rest, Some(false)),
        (_, Some(rest)) if !rest.is_empty() => (rest, Some(true)),
        _ => (word, None),
    }
}
