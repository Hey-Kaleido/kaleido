//! Dates, hours and lengths the way each language writes them.
use icu::{calendar::{Iso, week::WeekInformation}, list::{ListFormatter, options::ListFormatterOptions}, datetime::{DateTimeFormatter, NoCalendarFormatter, fieldsets::{E, MDE, T}, input::{Date, Time}, options::TimePrecision}, locale::Locale};
use jiff::{Timestamp, civil, tz::TimeZone};
use jiff_icu::ConvertFrom;

/// Regions that measure the weather in Fahrenheit.
const FAHRENHEIT: [&str; 6] = ["US", "LR", "BS", "BZ", "KY", "PW"];

/// Writes moments in one language.
pub struct Calendar {
    day: DateTimeFormatter<MDE>,
    weekday: DateTimeFormatter<E>,
    clock: NoCalendarFormatter<T>,
    hour: NoCalendarFormatter<T>,
    short: DateTimeFormatter<E>,
    list: ListFormatter,
    first_weekday: u8,
    uses_fahrenheit: bool,
}

impl Calendar {
    /// Follows a locale such as `es-MX`; English when it is unknown.
    pub fn new(locale: &str) -> Self {
        let locale: Locale = locale.replace('_', "-").parse().unwrap_or(Locale::UNKNOWN);
        let known = || (&locale).into();
        Self {
            day: DateTimeFormatter::try_new(known(), MDE::long()).expect("the data is part of the app"),
            weekday: DateTimeFormatter::try_new(known(), E::long()).expect("the data is part of the app"),
            clock: NoCalendarFormatter::try_new(known(), T::hm()).expect("the data is part of the app"),
            hour: NoCalendarFormatter::try_new(known(), T::hm().with_time_precision(TimePrecision::Hour)).expect("the data is part of the app"),
            short: DateTimeFormatter::try_new(known(), E::short()).expect("the data is part of the app"),
            list: ListFormatter::try_new_and((&locale).into(), ListFormatterOptions::default()).expect("the data is part of the app"),
            first_weekday: WeekInformation::try_new((&locale).into()).map_or(1, |week| week.first_weekday as u8),
            uses_fahrenheit: locale.id.region.is_some_and(|region| FAHRENHEIT.contains(&region.as_str())),
        }
    }

    /// "Sunday, December 27".
    pub fn day(&self, day: civil::Date) -> String {
        capitalized(&self.day.format(&Date::<Iso>::convert_from(day)).to_string())
    }

    /// "Sunday".
    pub fn weekday(&self, day: civil::Date) -> String {
        capitalized(&self.weekday.format(&Date::<Iso>::convert_from(day)).to_string())
    }

    /// "Mon, Tue, and Wed".
    pub fn weekdays(&self, days: impl IntoIterator<Item = civil::Date>) -> String {
        let names: Vec<_> = days.into_iter().map(|day| self.short.format(&Date::<Iso>::convert_from(day)).to_string()).collect();
        self.list.format_to_string(names.iter())
    }

    /// The days of the week, from 1 for Monday, in the order of the region.
    pub fn week(&self) -> [u8; 7] {
        std::array::from_fn(|index| (self.first_weekday - 1 + index as u8) % 7 + 1)
    }

    /// "4:00 – 4:30 PM", from two moments of a day.
    pub fn span(&self, start: Timestamp, end: Timestamp) -> String {
        joined(&self.clock(start), &self.clock(end))
    }

    /// "9:00 AM – 6:00 PM", from the minutes since midnight.
    pub fn minutes(&self, start: u16, end: u16) -> String {
        joined(&self.minute(start), &self.minute(end))
    }

    /// "S".
    pub fn letter(&self, day: civil::Date) -> String {
        self.weekday(day).chars().take(1).collect()
    }

    /// "9:30 AM", at the clock of the user.
    pub fn clock(&self, at: Timestamp) -> String {
        self.time(at.to_zoned_datetime(TimeZone::system()).time())
    }

    /// "9:30 AM", from the minutes since midnight.
    pub fn minute(&self, minute: u16) -> String {
        self.time(civil::time((minute / 60 % 24) as i8, (minute % 60) as i8, 0, 0))
    }

    /// "9 AM".
    pub fn hour(&self, at: Timestamp) -> String {
        unpadded(self.hour.format(&Time::convert_from(at.to_zoned_datetime(TimeZone::system()).time())).to_string())
    }

    /// "18°", in the unit of the region.
    pub fn degrees(&self, celsius: f64) -> String {
        let value = if self.uses_fahrenheit { celsius * 1.8 + 32.0 } else { celsius };
        format!("{}°", value.round() as i32)
    }

    fn time(&self, time: civil::Time) -> String {
        unpadded(self.clock.format(&Time::convert_from(time)).to_string())
    }
}

/// "30 min", "1 h" or "1 h 30 min".
pub fn length(minutes: u32) -> String {
    match (minutes / 60, minutes % 60) {
        (0, minutes) => format!("{minutes} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, minutes) => format!("{hours} h {minutes} min"),
    }
}

/// "4:05" or "1:04:05".
pub fn countdown(seconds: u64) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 { format!("{hours}:{minutes:02}:{seconds:02}") } else { format!("{minutes}:{seconds:02}") }
}

/// Both times share the half of the day when it is the same.
fn joined(start: &str, end: &str) -> String {
    let start = match (start.split_once(char::is_whitespace), end.split_once(char::is_whitespace)) {
        (Some((hour, half)), Some((_, other))) if half == other => hour,
        _ => start,
    };
    format!("{start} – {end}")
}

/// Clocks with two halves of the day write "6:00 p.m.", never "06:00 p.m.".
fn unpadded(text: String) -> String {
    match text.strip_prefix('0') {
        Some(rest) if rest.starts_with(|digit: char| digit.is_ascii_digit()) && text.contains(char::is_whitespace) => rest.to_owned(),
        _ => text,
    }
}

fn capitalized(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_language_writes_its_own_dates() {
        let day = civil::date(2026, 12, 27);
        assert_eq!(Calendar::new("es-MX").day(day), "Domingo, 27 de diciembre");
        assert_eq!(Calendar::new("en-US").day(day), "Sunday, December 27");
        assert!(!Calendar::new("nonsense!").weekday(day).is_empty());
    }

    #[test]
    fn the_region_chooses_the_unit() {
        assert_eq!(Calendar::new("es-MX").degrees(-0.2), "0°");
        assert_eq!(Calendar::new("en-US").degrees(20.0), "68°");
    }

    #[test]
    fn the_region_chooses_the_first_day() {
        assert_eq!([Calendar::new("es-MX").week()[0], Calendar::new("es-ES").week()[0]], [7, 1]);
        assert_eq!(Calendar::new("es-MX").weekdays([civil::date(2026, 12, 28), civil::date(2026, 12, 29), civil::date(2026, 12, 30)]), "lun, mar y mié");
    }

    #[test]
    fn a_span_says_the_half_of_the_day_once() {
        assert_eq!([joined("4:00 PM", "4:30 PM"), joined("9:00 AM", "6:00 PM"), joined("16:00", "16:30")], ["4:00 – 4:30 PM", "9:00 AM – 6:00 PM", "16:00 – 16:30"]);
    }

    #[test]
    fn lengths_are_short() {
        assert_eq!([length(30), length(60), length(90)], ["30 min", "1 h", "1 h 30 min"]);
        assert_eq!([countdown(245), countdown(3845)], ["4:05", "1:04:05"]);
    }
}
