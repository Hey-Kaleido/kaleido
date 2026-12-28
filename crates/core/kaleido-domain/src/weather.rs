//! The weather of one town. The forecast comes from outside; what it means for the user is decided here.
use jiff::{Timestamp, ToSpan, ZonedDateTime};
use serde::{Deserialize, Serialize};

const HOURS_AHEAD: usize = 6;
const HOURS_OF_A_DAY: i64 = 24;
const HOURS_OF_WARNING: i64 = 12;
/// The last steps of a forecast are this far apart.
const LONGEST_STEP_HOURS: i64 = 6;

/// A place, about one kilometer wide: its weather is the same and nobody learns where the user lives.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Town {
    /// Name on screen.
    pub name: String,
    /// Hundredths of a degree north.
    pub latitude: i32,
    /// Hundredths of a degree east.
    pub longitude: i32,
}

impl Town {
    /// Rounds the coordinates, in degrees. None when they are not on Earth.
    pub fn new(name: &str, latitude: f64, longitude: f64) -> Option<Self> {
        let is_valid = (-90.0..=90.0).contains(&latitude) && (-180.0..=180.0).contains(&longitude) && !name.trim().is_empty();
        let hundredths = |degrees: f64| (degrees * 100.0).round() as i32;
        is_valid.then(|| Self { name: name.trim().into(), latitude: hundredths(latitude), longitude: hundredths(longitude) })
    }

    /// Degrees north and east.
    pub fn degrees(&self) -> (f64, f64) {
        (f64::from(self.latitude) / 100.0, f64::from(self.longitude) / 100.0)
    }
}

/// How the sky looks, from the calmest to the roughest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sky {
    /// No clouds.
    Clear,
    /// Some clouds.
    PartlyCloudy,
    /// All clouds.
    Cloudy,
    /// Fog.
    Fog,
    /// Light rain or showers.
    LightRain,
    /// Rain.
    Rain,
    /// A lot of rain.
    HeavyRain,
    /// Rain and snow together.
    Sleet,
    /// Snow.
    Snow,
    /// Thunder, with or without rain.
    Thunder,
}

impl Sky {
    /// Whether something falls from it.
    pub fn is_wet(self) -> bool {
        self >= Self::LightRain
    }
}

/// The weather from one moment until the next one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeatherStep {
    /// When it starts.
    pub at: Timestamp,
    /// How the sky looks.
    pub sky: Sky,
    /// Whether the sun is down.
    pub is_night: bool,
    /// Degrees Celsius.
    pub celsius: f64,
}

/// The extremes of a stretch of time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeatherSpan {
    /// The roughest wet sky, or the one at noon when nothing falls.
    pub sky: Sky,
    /// Lowest temperature, in degrees Celsius.
    pub low: f64,
    /// Highest temperature, in degrees Celsius.
    pub high: f64,
}

/// What the user sees at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct WeatherReport {
    /// Right now.
    pub now: WeatherStep,
    /// The next hours, starting with the coming one.
    pub ahead: Vec<WeatherStep>,
    /// From now until this time tomorrow.
    pub day: WeatherSpan,
    /// Tomorrow, while the user is up.
    pub tomorrow: Option<WeatherSpan>,
    /// When something starts to fall, if it is dry now and it will soon.
    pub wet: Option<WeatherStep>,
}

/// Every known step, oldest first.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Forecast {
    /// The steps.
    pub steps: Vec<WeatherStep>,
}

fn span<'a>(steps: impl Iterator<Item = &'a WeatherStep>, noon: Timestamp) -> Option<WeatherSpan> {
    let steps: Vec<_> = steps.collect();
    let midday = steps.iter().min_by_key(|step| (step.at.as_second() - noon.as_second()).abs())?;
    let wet = steps.iter().map(|step| step.sky).filter(|sky| sky.is_wet()).max();
    let temperatures = || steps.iter().map(|step| step.celsius);
    Some(WeatherSpan {
        sky: wet.unwrap_or(midday.sky),
        low: temperatures().fold(f64::INFINITY, f64::min),
        high: temperatures().fold(f64::NEG_INFINITY, f64::max),
    })
}

impl Forecast {
    /// What it says at a moment. None when it does not reach it.
    pub fn at(&self, now: &ZonedDateTime) -> Option<WeatherReport> {
        let moment = now.timestamp();
        let hours = |count: i64| moment.checked_add(count.hours()).unwrap_or(moment);
        // A forecast that has just been made may start at the next hour.
        let current = self.steps.iter().rposition(|step| step.at <= moment).or_else(|| self.steps.first().filter(|step| step.at <= hours(1)).map(|_| 0))?;
        let current_step = self.steps[current];
        if current_step.at < hours(-LONGEST_STEP_HOURS) {
            return None;
        }
        let rest = &self.steps[current..];
        let tomorrow = now.date().tomorrow().ok().and_then(|day| {
            let local = |hour: i8| day.at(hour, 0, 0, 0).to_zoned_datetime(now.time_zone().clone()).ok().map(|at| at.timestamp());
            let (from, noon, to) = (local(7)?, local(13)?, local(22)?);
            span(rest.iter().filter(|step| (from..=to).contains(&step.at)), noon)
        });
        let wet = rest.iter().skip(1).take_while(|step| step.at <= hours(HOURS_OF_WARNING)).find(|step| step.sky.is_wet());
        Some(WeatherReport {
            now: current_step,
            ahead: rest.iter().skip(1).take(HOURS_AHEAD).copied().collect(),
            day: span(rest.iter().take_while(|step| step.at <= hours(HOURS_OF_A_DAY)), moment)?,
            tomorrow,
            wet: wet.filter(|_| !current_step.sky.is_wet()).copied(),
        })
    }
}
