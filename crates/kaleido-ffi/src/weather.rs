//! The weather exposed to the native apps.
use crate::desks::lock;
use jiff::ZonedDateTime;
use kaleido_application::{WeatherAnswer, WeatherDesk, WeatherError, WeatherSource};
use kaleido_domain::{Town, WeatherReport};
use kaleido_weather::MetNorway;
use std::sync::Mutex;

/// A place from its name and its degrees north and east, rounded to about one kilometer. None when it is not on Earth.
#[uniffi::export]
pub fn town_at(name: &str, latitude: f64, longitude: f64) -> Option<Town> {
    Town::new(name, latitude, longitude)
}

/// What a weather service answered, kept as it is until a [`WeatherKeeper`] takes it.
#[derive(Clone, uniffi::Object)]
pub struct WeatherNews(Result<WeatherAnswer, WeatherError>);

#[uniffi::export]
impl WeatherNews {
    /// An invented answer, to show the app without asking anyone.
    #[uniffi::constructor]
    pub fn sample(steps: Vec<kaleido_domain::WeatherStep>) -> Self {
        Self(Ok(WeatherAnswer { forecast: Some(kaleido_domain::Forecast { steps }), ..WeatherAnswer::default() }))
    }
}

/// Asks MET Norway for the weather. Sends the rounded coordinates and `stamp`, never the name of the town.
#[uniffi::export(async_runtime = "tokio")]
pub async fn read_weather(town: Town, stamp: Option<String>) -> WeatherNews {
    WeatherNews(MetNorway::default().read(&town, stamp.as_deref()).await)
}

/// Decides when to ask for the weather, and remembers it.
#[derive(Default, uniffi::Object)]
pub struct WeatherKeeper(Mutex<WeatherDesk>);

#[uniffi::export]
impl WeatherKeeper {
    /// Knows nothing yet.
    #[uniffi::constructor]
    pub fn new() -> Self {
        Self::default()
    }

    /// Follows the town of the user. True when its weather must be asked for now; `is_wanted` means that someone will see it.
    pub fn follow(&self, town: Option<Town>, is_wanted: bool) -> bool {
        lock(&self.0).follow(town.as_ref(), is_wanted, ZonedDateTime::now().timestamp())
    }

    /// Mark of the last answer, to send with the next question.
    pub fn stamp(&self) -> Option<String> {
        lock(&self.0).stamp().map(Into::into)
    }

    /// Keeps an answer. It is ignored when the user has moved.
    pub fn take(&self, town: &Town, news: &WeatherNews) {
        lock(&self.0).answered(town, news.0.clone(), ZonedDateTime::now().timestamp());
    }

    /// Whether the last question failed.
    pub fn has_failed(&self) -> bool {
        lock(&self.0).has_failed()
    }

    /// Whether an answer is on its way.
    pub fn is_asking(&self) -> bool {
        lock(&self.0).is_asking()
    }

    /// What the forecast says now; none when nothing is known.
    pub fn report(&self) -> Option<WeatherReport> {
        lock(&self.0).report(&ZonedDateTime::now())
    }
}
