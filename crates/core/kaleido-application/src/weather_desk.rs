//! When to ask for the weather, and what is known about it.
use crate::{WeatherAnswer, WeatherError};
use jiff::{Timestamp, ToSpan, ZonedDateTime};
use kaleido_domain::{Forecast, Town, WeatherReport};

const SHORTEST_WAIT_SECONDS: i64 = 10 * 60;
const FIRST_PAUSE_SECONDS: i64 = 60;
const LONGEST_PAUSE_SECONDS: i64 = 60 * 60;
/// Computers do not ask all at once.
const SPREAD_SECONDS: i64 = 3 * 60;

/// Remembers one forecast and asks again only when the service says that there may be a new one.
#[derive(Debug, Default)]
pub struct WeatherDesk {
    town: Option<Town>,
    forecast: Option<Forecast>,
    stamp: Option<String>,
    wait_until: Option<Timestamp>,
    is_asking: bool,
    failures: u32,
}

impl WeatherDesk {
    /// Follows the town of the user. True when its weather must be asked for now; `is_wanted` means that someone will see it.
    pub fn follow(&mut self, town: Option<&Town>, is_wanted: bool, now: Timestamp) -> bool {
        if self.town.as_ref() != town {
            *self = Self { town: town.cloned(), ..Self::default() };
        }
        let is_due = is_wanted && town.is_some() && !self.is_asking && self.wait_until.is_none_or(|at| at <= now);
        self.is_asking |= is_due;
        is_due
    }

    /// Mark of the last answer, so the service does not repeat it.
    pub fn stamp(&self) -> Option<&str> {
        self.stamp.as_deref()
    }

    /// Whether the last question failed.
    pub fn has_failed(&self) -> bool {
        self.failures > 0
    }

    /// Whether an answer is on its way.
    pub fn is_asking(&self) -> bool {
        self.is_asking
    }

    /// Keeps an answer. It is ignored when the user has moved.
    pub fn answered(&mut self, town: &Town, answer: Result<WeatherAnswer, WeatherError>, now: Timestamp) {
        if self.town.as_ref() != Some(town) {
            return;
        }
        self.is_asking = false;
        let wait = match answer {
            Ok(answer) => {
                self.failures = 0;
                if let Some(forecast) = answer.forecast {
                    self.forecast = Some(forecast);
                    self.stamp = answer.stamp;
                }
                let spread = i64::from(town.latitude) * 31 + i64::from(town.longitude);
                let fresh = answer.expires.map_or(0, |at| at.as_second() - now.as_second());
                fresh.max(SHORTEST_WAIT_SECONDS) + spread.rem_euclid(SPREAD_SECONDS)
            }
            Err(error) => {
                self.failures += 1;
                match error {
                    WeatherError::Busy => LONGEST_PAUSE_SECONDS,
                    WeatherError::Unreachable => (FIRST_PAUSE_SECONDS << (self.failures - 1).min(6)).min(LONGEST_PAUSE_SECONDS),
                }
            }
        };
        self.wait_until = now.checked_add(wait.seconds()).ok();
    }

    /// What the forecast says now; none when nothing is known.
    pub fn report(&self, now: &ZonedDateTime) -> Option<WeatherReport> {
        self.forecast.as_ref()?.at(now)
    }
}
