//! Moments: the model says which day and hour the user meant, and the calendar is worked out here.
use super::{Accepts, Field, quote};
use crate::catalog::NONE;
use jiff::{ToSpan, ZonedDateTime, civil::{Date, DateTime, Time, Weekday}};

const DAYS: [&str; 13] =
    [NONE, SOON, "today", "tomorrow", "day_after_tomorrow", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday", NUMBERED];
const WEEKDAYS: [Weekday; 7] =
    [Weekday::Monday, Weekday::Tuesday, Weekday::Wednesday, Weekday::Thursday, Weekday::Friday, Weekday::Saturday, Weekday::Sunday];
const MONTHS: [&str; 13] =
    [NONE, "january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
/// Position of Monday in `DAYS`.
const FIRST_WEEKDAY: usize = 5;
/// Some time from now, such as "in an hour".
const SOON: &str = "minutes_from_now";
/// A day such as "the 5th".
const NUMBERED: &str = "numbered_day";
const LONGEST_WAIT: u32 = 31 * 24 * 60;
/// How many answers [`read`] takes.
pub(super) const FIELDS: usize = 6;

/// What to ask for a moment. [`read`] takes the answers in this order.
pub(super) fn fields() -> [Field; FIELDS] {
    let field = |name: &str, about: &str, accepts| Field { name: name.into(), about: about.into(), accepts };
    let one_of = |names: &[&str]| Accepts::OneOf { options: names.iter().map(|name| (*name).to_owned()).collect() };
    [
        field("when", "the exact words of the user that say the day or the hour; none if there are no such words", Accepts::Words),
        field("day", "minutes_from_now for a wait such as in an hour; numbered_day for a date such as the 5th or May 3", one_of(&DAYS)),
        field("wait", "the minutes of the wait, only with minutes_from_now; otherwise none", Accepts::Words),
        field("number", "1 to 31, only with numbered_day; otherwise none", Accepts::Words),
        field("month", "none unless the user named a month", one_of(&MONTHS)),
        field("hour", "as 24-hour HH:MM; none if the user said no hour", Accepts::Words),
    ]
}

/// The next moment that fits, written as the catalog reads it. None when the user said none.
pub(super) fn read(answers: &[&str], request: &str, now: &ZonedDateTime) -> Option<String> {
    let [words, day, wait, number, month, hour] = answers.try_into().ok()?;
    // A small model fills every field. Without words of the user behind them, they are made up.
    if quote::is_none(words) || quote::quote(words, request).is_none() {
        return None;
    }
    if day == SOON {
        let minutes = wait.trim().parse::<u32>().ok().filter(|minutes| (1..=LONGEST_WAIT).contains(minutes))?;
        return Some(written(now.datetime().checked_add(i64::from(minutes).minutes()).ok()?));
    }
    let (clock, today) = (now.datetime(), now.date());
    // Midnight without a number is how a small model says none.
    let hour = hour_of(hour).filter(|hour| *hour != Time::midnight() || words.contains(|letter: char| letter.is_ascii_digit()));
    let is_past = |date: Date| hour.map_or(date <= today, |hour| date.to_datetime(hour) <= clock);
    // A number in the user's words that is not the hour is a day, whatever else the model chose.
    let written_day = day_number(words, hour);
    let (day, number) = written_day.as_ref().map_or((day, number), |number| (NUMBERED, number.as_str()));
    let date = match (day_of(day, number, month, today), hour) {
        // What is over today is about the next time.
        (Some((date, false)), Some(_)) if date == today && is_past(date) => return next_hour(hour?, clock),
        (Some((date, true)), _) if is_past(date) => date.checked_add(1.week()).ok()?,
        (Some((date, _)), _) => date,
        (None, Some(hour)) => return next_hour(hour, clock),
        (None, None) => return None,
    };
    Some(hour.map_or_else(|| date.to_string(), |hour| written(date.to_datetime(hour))))
}

/// The next time the clock says that hour. "At eight", said in the afternoon, is tonight.
fn next_hour(hour: Time, clock: DateTime) -> Option<String> {
    let at = clock.date().to_datetime(hour);
    let tonight = (hour.hour() < 12).then(|| at.checked_add(12.hours()).ok()).flatten();
    [Some(at), tonight, at.checked_add(1.day()).ok()].into_iter().flatten().find(|at| *at > clock).map(written)
}

/// The hour a model wrote: "09:00" or just "9".
pub(super) fn hour_of(text: &str) -> Option<Time> {
    let text = text.trim();
    text.parse().ok().or_else(|| Time::new(text.parse().ok()?, 0, 0, 0).ok())
}

/// Whether the words have that hour in digits, on a clock of 12 or 24 hours.
pub(super) fn says_hour(words: &str, hour: Time) -> bool {
    numbers(words).any(|number| is_hour(number, hour))
}

fn is_hour(number: i8, hour: Time) -> bool {
    number == hour.hour() || number == hour.hour() - 12
}

fn numbers(words: &str) -> impl Iterator<Item = i8> {
    words.split(|letter: char| !letter.is_ascii_digit()).filter_map(|digits| digits.parse().ok())
}

/// The day of a month in the words: the number that is neither the hour nor its minutes, even if the model misread it.
fn day_number(words: &str, hour: Option<Time>) -> Option<String> {
    let mut rest: Vec<_> = numbers(words).collect();
    if let Some(hour) = hour {
        if let Some(at) = rest.iter().rposition(|number| is_hour(*number, hour)) {
            rest.remove(at);
        }
        if let Some(at) = rest.iter().rposition(|number| *number == hour.minute()) {
            rest.remove(at);
        }
    }
    rest.first().filter(|day| (1..=31).contains(*day)).map(i8::to_string)
}

/// The day, and whether it is one of the week, which comes back.
fn day_of(day: &str, number: &str, month: &str, today: Date) -> Option<(Date, bool)> {
    match day {
        "today" => Some((today, false)),
        "tomorrow" => Some((today.tomorrow().ok()?, false)),
        "day_after_tomorrow" => Some((today.checked_add(2.days()).ok()?, false)),
        NUMBERED => {
            let month = MONTHS.iter().position(|name| *name == month).filter(|at| *at > 0).and_then(|at| i8::try_from(at).ok());
            crate::parser::next_date(today, number.trim().parse().ok()?, month).map(|date| (date, false))
        }
        _ => {
            let wanted = WEEKDAYS.get(DAYS.iter().position(|name| *name == day)?.checked_sub(FIRST_WEEKDAY)?)?;
            Some((today.checked_add(i64::from(today.weekday().until(*wanted)).days()).ok()?, true))
        }
    }
}

fn written(at: DateTime) -> String {
    at.strftime("%Y-%m-%dT%H:%M").to_string()
}
