//! English grammar.
use super::{
    ClockTime, DayPart, POMODORO_MINUTES, Slots, Token, awake_span_from, contains_phrase, count_words, event_from, next_date, reminder_from,
    split_meridiem, title_from, tokenize,
};
use crate::{Command, MusicAction};
use jiff::{ToSpan, ZonedDateTime, civil::{Date, Weekday}};

const TRAILING: &[&str] = &["and", "at", "on", "the", "to", "for", "please", "by"];

/// How much the sentence looks English.
pub(super) fn score(input: &str) -> usize {
    const COMMON: &[&str] = &[
        "the", "my", "to", "for", "at", "in", "on", "an", "with", "of", "and", "what", "whats", "this", "next", "tomorrow", "today", "tonight",
        "remind", "schedule", "set", "add", "create", "start", "stop", "cancel", "keep", "minutes", "minute", "hours", "hour", "until",
    ];
    count_words(input, COMMON)
}

/// Turns an English sentence into a command.
pub(super) fn interpret(input: &str, now: &ZonedDateTime) -> Command {
    let mut tokens = tokenize(input);
    let text = tokens.iter().map(|t| t.norm.as_str()).collect::<Vec<_>>().join(" ");
    let has = |phrases: &[&str]| phrases.iter().any(|p| contains_phrase(&text, p));

    if has(&["remind me", "reminder", "remember to", "dont let me forget"]) {
        let slots = extract(&mut tokens, now);
        for phrase in [&["remind", "me"][..], &["dont", "let", "me", "forget"], &["remember"], &["reminder"]] {
            drop_phrase(&mut tokens, phrase);
        }
        let title = title_from(tokens, &["add", "create", "set", "a", "an", "to", "that", "about", "for", "please"], TRAILING);
        return reminder_from(title, &slots, now);
    }
    if has(&["what do i have", "whats on", "whats next", "my day", "my agenda", "my schedule", "my calendar", "my meetings", "my reminders"]) {
        return Command::ShowDay;
    }
    if has(&["timer", "pomodoro", "countdown"]) {
        let amount = (0..tokens.len()).find_map(|i| read_quantity(&norms(&tokens[i..])).map(|(minutes, _)| minutes));
        return match amount {
            Some(minutes) => Command::StartTimer { minutes: minutes.clamp(1, 24 * 60) as u32 },
            None if has(&["cancel", "stop", "remove", "turn off", "end"]) => Command::StopTimer,
            None => Command::StartTimer { minutes: POMODORO_MINUTES as u32 },
        };
    }
    if !has(&["meeting", "call", "appointment", "event", "lunch", "dinner", "breakfast"]) {
        if has(&["go to sleep", "let it sleep", "let my mac sleep", "let the mac sleep", "you can sleep", "stop staying awake"]) {
            return Command::StopAwake;
        }
        if has(&["awake", "dont sleep", "dont let it sleep", "dont fall asleep"]) {
            let until = tokens.iter().any(|t| matches!(t.norm.as_str(), "until" | "till"));
            return Command::StartAwake { span: awake_span_from(&extract(&mut tokens, now), until, now) };
        }
        if let Some(action) = music_action(&text) {
            return Command::Music { action };
        }
    }
    if has(&["schedule", "book", "add", "create", "set up", "put"]) {
        let slots = extract(&mut tokens, now);
        let title = title_from(
            tokens,
            &["schedule", "book", "add", "create", "set", "up", "put", "a", "an", "the", "event", "new", "please", "for"],
            TRAILING,
        );
        return event_from(title, &slots, now);
    }
    Command::Unknown
}

fn music_action(text: &str) -> Option<MusicAction> {
    let has = |phrases: &[&str]| phrases.iter().any(|p| contains_phrase(text, p));
    if has(&["pause", "stop the music", "stop music"]) {
        Some(MusicAction::Pause)
    } else if has(&["next song", "next track", "skip", "skip this song"]) {
        Some(MusicAction::Next)
    } else if has(&["previous song", "previous track", "last song", "go back a song"]) {
        Some(MusicAction::Previous)
    } else if has(&["play music", "play the music", "play some music", "resume", "resume the music"]) || text == "play" {
        Some(MusicAction::Play)
    } else {
        None
    }
}

fn extract(tokens: &mut Vec<Token>, now: &ZonedDateTime) -> Slots {
    let mut slots = Slots::default();
    let mut i = 0;
    while i < tokens.len() {
        let words = norms(&tokens[i..]);
        let used = match_offset(&words, &mut slots)
            .or_else(|| match_duration(&words, &mut slots))
            .or_else(|| match_part(&words, &mut slots, now))
            .or_else(|| match_time(&words, &mut slots))
            .or_else(|| match_day(&words, &mut slots, now));
        match used {
            Some(count) => drop(tokens.drain(i..i + count)),
            None => i += 1,
        }
    }
    slots
}

/// Reads "half an hour", "an hour and a half", "20 minutes". Returns minutes and tokens used.
fn read_quantity(words: &[&str]) -> Option<(i64, usize)> {
    match words {
        ["half", "an", "hour", ..] => return Some((30, 3)),
        ["half", "hour", ..] => return Some((30, 2)),
        ["a", "quarter", "of", "an", "hour", ..] => return Some((15, 5)),
        ["a", "couple", "of", "hours", ..] => return Some((120, 4)),
        _ => {}
    }
    let amount = match *words.first()? {
        "a" | "an" => 1,
        word => number(word)?,
    };
    match *words.get(1)? {
        "minute" | "minutes" | "min" | "mins" => Some((amount, 2)),
        "hour" | "hours" | "hr" | "hrs" => match &words[2..] {
            ["and", "a", "half", ..] => Some((amount * 60 + 30, 5)),
            _ => Some((amount * 60, 2)),
        },
        _ => None,
    }
}

fn match_offset(words: &[&str], slots: &mut Slots) -> Option<usize> {
    let ["in", rest @ ..] = words else { return None };
    if let Some((minutes, used)) = read_quantity(rest) {
        slots.offset_minutes = Some(minutes);
        return Some(1 + used);
    }
    let amount = match *rest.first()? {
        "a" => 1,
        word => number(word)?,
    };
    let days = match *rest.get(1)? {
        "day" | "days" => amount,
        "week" | "weeks" => amount * 7,
        _ => return None,
    };
    slots.offset_minutes = Some(days * 24 * 60);
    Some(3)
}

fn match_duration(words: &[&str], slots: &mut Slots) -> Option<usize> {
    let ["for", rest @ ..] = words else { return None };
    let (minutes, used) = read_quantity(rest)?;
    slots.duration = Some(minutes);
    Some(1 + used)
}

fn match_part(words: &[&str], slots: &mut Slots, now: &ZonedDateTime) -> Option<usize> {
    let part = |word: &str| match word {
        "morning" => Some(DayPart::Morning),
        "afternoon" => Some(DayPart::Afternoon),
        "evening" | "night" => Some(DayPart::Night),
        _ => None,
    };
    let (found, used) = match words {
        ["in", "the", word, ..] => (part(word)?, 3),
        ["at", "night", ..] => (DayPart::Night, 2),
        ["tonight", ..] => (DayPart::Night, 1),
        ["this", word, ..] => (part(word)?, 2),
        ["tomorrow", word, ..] => {
            let found = part(word)?;
            slots.day = Some(now.date().tomorrow().ok()?);
            (found, 2)
        }
        _ => return None,
    };
    slots.part = Some(found);
    Some(used)
}

fn match_time(words: &[&str], slots: &mut Slots) -> Option<usize> {
    let lead = usize::from(matches!(words.first(), Some(&("at" | "until" | "till" | "by" | "from"))));
    let rest = &words[lead..];
    let mut set = |hour: i64, minute: i64, exact: bool| slots.time = Some(ClockTime { hour: hour as i8, minute: minute as i8, exact });
    match rest {
        ["noon", ..] => {
            set(12, 0, true);
            return Some(lead + 1);
        }
        ["midnight", ..] if lead == 1 => {
            set(23, 59, true);
            return Some(lead + 1);
        }
        _ => {}
    }
    let (shift, skip) = match rest {
        ["half", "past", ..] => (30, 2),
        ["quarter", "past", ..] => (15, 2),
        ["quarter", "to", ..] => (-15, 2),
        _ => (0, 0),
    };
    let word = *rest.get(skip)?;
    let (digits, suffix) = split_meridiem(word);
    let (mut hour, minute) = match digits.split_once(':') {
        Some((h, m)) => (h.parse::<i64>().ok()?, m.parse::<i64>().ok()?),
        None => (number(digits)?, 0),
    };
    if !(0..=23).contains(&hour) || !(0..=59).contains(&minute) {
        return None;
    }
    let mut used = skip + 1;
    let meridiem = suffix.or_else(|| match rest.get(used) {
        Some(&"am") => Some(false),
        Some(&"pm") => Some(true),
        _ => None,
    });
    // Without a preposition only "4pm", "4 pm" or "16:30" is clearly a time.
    if lead == 0 && skip == 0 && meridiem.is_none() && !digits.contains(':') {
        return None;
    }
    used += usize::from(meridiem.is_some() && suffix.is_none());
    used += usize::from(rest.get(used) == Some(&"oclock"));
    let exact = meridiem.is_some() || hour > 12 || hour == 0;
    match meridiem {
        Some(true) if hour < 12 => hour += 12,
        Some(false) if hour == 12 => hour = 0,
        _ => {}
    }
    let total = (hour * 60 + minute + shift).rem_euclid(24 * 60);
    set(total / 60, total % 60, exact);
    Some(lead + used)
}

fn match_day(words: &[&str], slots: &mut Slots, now: &ZonedDateTime) -> Option<usize> {
    let today = now.date();
    let (day, used): (Date, usize) = match words {
        ["the", "day", "after", "tomorrow", ..] => (today.checked_add(2.days()).ok()?, 4),
        ["day", "after", "tomorrow", ..] => (today.checked_add(2.days()).ok()?, 3),
        ["today", ..] => (today, 1),
        ["tomorrow", ..] => (today.tomorrow().ok()?, 1),
        _ => {
            let lead = usize::from(matches!(words.first(), Some(&("on" | "next" | "this"))));
            let rest = &words[lead..];
            if let Some(target) = rest.first().and_then(|word| weekday(word)) {
                (today.nth_weekday(1, target).ok()?, lead + 1)
            } else if let Some((month, day)) = rest.first().and_then(|word| month(word)).zip(rest.get(1).and_then(|word| ordinal(word))) {
                (next_date(today, day as i8, Some(month))?, lead + 2)
            } else if let (["on", "the", day, ..], true) = (words, lead == 1) {
                (next_date(today, ordinal(day)? as i8, None)?, 3)
            } else {
                return None;
            }
        }
    };
    slots.day = Some(day);
    Some(used)
}

fn norms(tokens: &[Token]) -> Vec<&str> {
    tokens.iter().map(|t| t.norm.as_str()).collect()
}

fn drop_phrase(tokens: &mut Vec<Token>, phrase: &[&str]) {
    if let Some(at) = tokens.windows(phrase.len()).position(|window| norms(window) == phrase) {
        tokens.drain(at..at + phrase.len());
    }
}

fn ordinal(word: &str) -> Option<i64> {
    let digits = ["st", "nd", "rd", "th"].iter().find_map(|suffix| word.strip_suffix(suffix)).unwrap_or(word);
    digits.parse().ok().filter(|day| (1..=31).contains(day))
}

fn number(word: &str) -> Option<i64> {
    const WORDS: [&str; 21] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen",
        "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty",
    ];
    match word {
        "thirty" => Some(30),
        "forty" => Some(40),
        "fifty" => Some(50),
        _ => WORDS.iter().position(|w| *w == word).map(|n| n as i64).or_else(|| word.parse().ok().filter(|n| (0..=10_000).contains(n))),
    }
}

fn weekday(word: &str) -> Option<Weekday> {
    Some(match word {
        "monday" => Weekday::Monday,
        "tuesday" => Weekday::Tuesday,
        "wednesday" => Weekday::Wednesday,
        "thursday" => Weekday::Thursday,
        "friday" => Weekday::Friday,
        "saturday" => Weekday::Saturday,
        "sunday" => Weekday::Sunday,
        _ => return None,
    })
}

fn month(word: &str) -> Option<i8> {
    ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"]
        .iter()
        .position(|name| *name == word)
        .map(|index| index as i8 + 1)
}
