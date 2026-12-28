//! The weather of the town the user wrote, asked for only when it is wanted.
use super::{App, fill};
use crate::{calendar::Calendar, palette, platform::pretend, ui::{AssistantState, Glyph, SkyStep}, words::Words};
use jiff::Timestamp;
use kaleido_application::{Outcome, WeatherDesk, WeatherSource};
use kaleido_domain::{Sky, Town, WeatherReport, WeatherSpan, WeatherStep};
use kaleido_weather::MetNorway;
use slint::{Color, ComponentHandle};
use std::rc::Rc;

const CREDIT: &str = "Data from [MET Norway](https://www.met.no/en), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), rounded by Kaleido.";

/// How the search for a town goes.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Search {
    /// Nothing was searched.
    #[default]
    Idle,
    /// Asking.
    Searching,
    /// No town has that name.
    Missing,
    /// Nobody answered.
    Failed,
    /// Several have it.
    Found(Vec<Town>),
}

/// What is known about the weather.
#[derive(Default)]
pub struct Part {
    desk: WeatherDesk,
    report: Option<WeatherReport>,
    waits_to_tell: bool,
    /// Search of the settings.
    pub search: Search,
}

impl Part {
    /// Whether there is something to show.
    pub fn has_report(&self) -> bool {
        self.report.is_some()
    }
}

impl App {
    fn town(&self) -> Option<Town> {
        self.engine.borrow().settings().town.clone()
    }

    pub(super) fn tick_weather(self: &Rc<Self>) {
        let is_wanted = self.is_open() && self.engine.borrow().assistant().shows_weather;
        self.follow_weather(is_wanted);
    }

    fn follow_weather(self: &Rc<Self>, is_wanted: bool) {
        let town = self.town();
        let is_due = self.weather.borrow_mut().desk.follow(town.as_ref(), is_wanted, Timestamp::now());
        if let (true, Some(town)) = (is_due, town) {
            let stamp = self.weather.borrow().desk.stamp().map(str::to_owned);
            let (asked, pretends) = (town.clone(), self.system.pretends);
            self.later(async move { if pretends { Ok(pretend::weather()) } else { MetNorway::default().read(&asked, stamp.as_deref()).await } }, move |app, answer| {
                app.weather.borrow_mut().desk.answered(&town, answer, Timestamp::now());
                app.read_report();
                let waits = std::mem::take(&mut app.weather.borrow_mut().waits_to_tell);
                if waits {
                    app.say_weather();
                }
                app.refresh();
            });
        }
        self.read_report();
    }

    fn read_report(&self) {
        let now = self.engine.borrow().now();
        let mut part = self.weather.borrow_mut();
        part.report = part.desk.report(&now);
    }

    /// Answers a question about the weather, once it arrives.
    pub(super) fn tell_weather(self: &Rc<Self>) {
        if self.town().is_none() {
            self.show_settings(Some(crate::ui::SettingsPage::Weather));
            let text = self.words().say("Tell me your town first, in Settings.");
            return self.done(Outcome::Problem { text });
        }
        self.follow_weather(true);
        if self.weather.borrow().desk.is_asking() {
            self.weather.borrow_mut().waits_to_tell = true;
        } else {
            self.say_weather();
        }
    }

    fn say_weather(self: &Rc<Self>) {
        let (words, calendar) = (self.words(), self.calendar());
        let summary = self.town().and_then(|town| self.weather.borrow().report.as_ref().map(|report| summary(report, &town, &words, &calendar)));
        self.done(match summary {
            Some(text) => Outcome::Told { text },
            None => Outcome::Problem { text: words.say("The weather did not arrive. Try again in a while.") },
        });
    }

    pub(super) fn find_town(self: &Rc<Self>, name: &str) {
        let name = name.trim().to_owned();
        if name.is_empty() || self.weather.borrow().search == Search::Searching {
            return;
        }
        self.weather.borrow_mut().search = Search::Searching;
        self.later(self.system.towns.find(name), |app, towns| {
            match towns {
                Ok(mut towns) if towns.len() == 1 => app.live_in(towns.pop()),
                Ok(towns) => app.weather.borrow_mut().search = if towns.is_empty() { Search::Missing } else { Search::Found(towns) },
                Err(_) => app.weather.borrow_mut().search = Search::Failed,
            }
            app.refresh();
        });
        self.refresh();
    }

    pub(super) fn live_in(self: &Rc<Self>, town: Option<Town>) {
        self.prefer(|settings| settings.town = town);
        self.weather.borrow_mut().search = Search::Idle;
        self.follow_weather(false);
        self.refresh();
    }

    pub(super) fn show_weather_card(&self) {
        let (state, words, calendar) = (self.window.global::<AssistantState>(), self.words(), self.calendar());
        let part = self.weather.borrow();
        let (Some(town), Some(report)) = (self.town(), &part.report) else { return };
        let extremes = |span: &WeatherSpan| words.fill("H:%@ L:%@", &[&calendar.degrees(span.high), &calendar.degrees(span.low)]);
        state.set_town(town.name.as_str().into());
        state.set_degrees(calendar.degrees(report.now.celsius).into());
        state.set_now(sky_step(&report.now, &words, &calendar));
        state.set_range(extremes(&report.day).into());
        fill!(state, get_ahead, set_ahead, report.ahead.iter().map(|step| sky_step(step, &words, &calendar)).collect());
        state.set_warning(report.wet.as_ref().map(|wet| warning(wet, &words, &calendar)).unwrap_or_default().into());
        state.set_has_tomorrow(report.tomorrow.is_some());
        if let Some(span) = &report.tomorrow {
            let (glyph, tint) = picture(span.sky, false);
            state.set_tomorrow(SkyStep { time: "".into(), glyph, tint, degrees: extremes(span).into(), sky: words.say(name(span.sky)).into() });
        }
    }

    /// Who the weather comes from, as the license asks.
    pub(super) fn credit(&self) -> slint::StyledText {
        super::assistant::styled(&self.words().say(CREDIT))
    }
}

fn sky_step(step: &WeatherStep, words: &Words, calendar: &Calendar) -> SkyStep {
    let (glyph, tint) = picture(step.sky, step.is_night);
    SkyStep { time: calendar.hour(step.at).into(), glyph, tint, degrees: calendar.degrees(step.celsius).into(), sky: words.say(name(step.sky)).into() }
}

fn warning(step: &WeatherStep, words: &Words, calendar: &Calendar) -> String {
    words.fill("From %@: %@.", &[&calendar.hour(step.at), &words.say(name(step.sky))])
}

fn summary(report: &WeatherReport, town: &Town, words: &Words, calendar: &Calendar) -> String {
    let sky = |sky| words.say(name(sky));
    let mut parts = vec![
        words.fill("%@: %@. %@.", &[&town.name, &calendar.degrees(report.now.celsius), &sky(report.now.sky)]),
        words.fill("Between %@ and %@ in the next 24 hours.", &[&calendar.degrees(report.day.low), &calendar.degrees(report.day.high)]),
    ];
    parts.extend(report.wet.as_ref().map(|wet| warning(wet, words, calendar)));
    parts.extend(report.tomorrow.as_ref().map(|span| words.fill("Tomorrow: %@, from %@ to %@.", &[&sky(span.sky), &calendar.degrees(span.low), &calendar.degrees(span.high)])));
    parts.join(" ")
}

fn name(sky: Sky) -> &'static str {
    match sky {
        Sky::Clear => "Clear sky",
        Sky::PartlyCloudy => "Partly cloudy",
        Sky::Cloudy => "Cloudy",
        Sky::Fog => "Fog",
        Sky::LightRain => "Light rain",
        Sky::Rain => "Rain",
        Sky::HeavyRain => "Heavy rain",
        Sky::Sleet => "Sleet",
        Sky::Snow => "Snow",
        Sky::Thunder => "Thunderstorm",
    }
}

/// Each picture has one color, the one that tells it apart.
fn picture(sky: Sky, is_night: bool) -> (Glyph, Color) {
    match (sky, is_night) {
        (Sky::Clear, false) => (Glyph::Sun, palette::SUN),
        (Sky::Clear, true) => (Glyph::Night, palette::WHITE),
        (Sky::PartlyCloudy, false) => (Glyph::CloudSun, palette::SUN),
        (Sky::PartlyCloudy, true) => (Glyph::CloudMoon, palette::WHITE),
        (Sky::Cloudy, _) => (Glyph::Cloud, palette::WHITE),
        (Sky::Fog, _) => (Glyph::Fog, palette::WHITE),
        (Sky::LightRain | Sky::Rain | Sky::HeavyRain | Sky::Sleet, _) => (Glyph::Rain, palette::SKY),
        (Sky::Snow, _) => (Glyph::Snow, palette::WHITE),
        (Sky::Thunder, _) => (Glyph::Thunder, palette::SUN),
    }
}
