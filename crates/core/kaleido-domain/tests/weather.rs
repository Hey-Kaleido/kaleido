//! What a forecast means for the user.
use jiff::{Timestamp, ToSpan, ZonedDateTime, civil::date, tz::TimeZone};
use kaleido_domain::{Command, Forecast, Sky, Town, WeatherStep, interpret};

fn now() -> ZonedDateTime {
    date(2026, 12, 25).at(15, 20, 0, 0).to_zoned_datetime(TimeZone::UTC).unwrap()
}

fn step(hours: i64, sky: Sky, celsius: f64) -> WeatherStep {
    let start: Timestamp = "2026-12-25T15:00:00Z".parse().unwrap();
    WeatherStep { at: start.checked_add(hours.hours()).unwrap(), sky, is_night: false, celsius }
}

#[test]
fn a_town_is_rounded_and_must_exist() {
    let town = Town::new(" Mérida ", 20.967_37, -89.592_586).unwrap();
    assert_eq!((town.name.as_str(), town.degrees()), ("Mérida", (20.97, -89.59)));
    for (name, latitude, longitude) in [("a", 91.0, 0.0), ("a", 0.0, -181.0), ("a", f64::NAN, 0.0), (" ", 0.0, 0.0)] {
        assert_eq!(Town::new(name, latitude, longitude), None);
    }
}

#[test]
fn the_report_follows_the_clock() {
    let steps = (0..48).map(|hour| step(hour, if hour == 5 || hour == 24 { Sky::Rain } else { Sky::Clear }, hour as f64)).collect();
    let forecast = Forecast { steps };
    let report = forecast.at(&now()).unwrap();
    assert_eq!(report.now, step(0, Sky::Clear, 0.0));
    assert_eq!(report.ahead.iter().map(|step| step.celsius).collect::<Vec<_>>(), [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    assert_eq!(report.wet, Some(step(5, Sky::Rain, 5.0)));
    assert_eq!((report.day.low, report.day.high), (0.0, 24.0));
    let tomorrow = report.tomorrow.unwrap();
    assert_eq!((tomorrow.sky, tomorrow.low, tomorrow.high), (Sky::Rain, 16.0, 31.0));
    let later = forecast.at(&now().checked_add(5.hours()).unwrap()).unwrap();
    assert_eq!((later.now.sky, later.wet), (Sky::Rain, None));
}

#[test]
fn an_old_forecast_says_nothing() {
    let forecast = Forecast { steps: vec![step(0, Sky::Clear, 20.0)] };
    assert!(forecast.at(&now()).is_some());
    assert!(forecast.at(&now().checked_sub(1.hour()).unwrap()).is_some());
    assert!(forecast.at(&now().checked_sub(3.hours()).unwrap()).is_none());
    assert!(forecast.at(&now().checked_add(8.hours()).unwrap()).is_none());
    assert!(Forecast::default().at(&now()).is_none());
}

#[test]
fn the_weather_is_asked_for_in_every_language() {
    for input in [
        "What's the weather?", "will it rain tomorrow", "¿Qué clima hace?", "va a llover hoy", "¿Cómo está el clima?", "muéstrame el clima", "Vai chover amanhã?",
        "Quel temps fait-il ?",
    ] {
        assert_eq!(interpret(input, &now()), Command::ShowWeather, "{input}");
    }
    for input in ["recuérdame ver el clima mañana", "busca el clima en París"] {
        assert_ne!(interpret(input, &now()), Command::ShowWeather, "{input}");
    }
}
