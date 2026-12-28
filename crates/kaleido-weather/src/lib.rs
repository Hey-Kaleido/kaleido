//! Asks MET Norway, a free and open service, for the weather. Sends rounded coordinates, nothing else.
mod towns;

pub use towns::OpenStreetMap;

use jiff::{Timestamp, fmt::rfc2822};
use kaleido_application::{WeatherAnswer, WeatherError, WeatherSource};
use kaleido_domain::{Forecast, Sky, Town, WeatherStep};
use reqwest::{Client, StatusCode, header::{EXPIRES, HeaderMap, HeaderName, IF_MODIFIED_SINCE, LAST_MODIFIED}, redirect::Policy};
use serde::Deserialize;
use std::time::Duration;

const SERVER: &str = "https://api.met.no";
/// The service asks every app to say its name.
const AGENT: &str = concat!("Kaleido/", env!("CARGO_PKG_VERSION"), " (https://heykaleido.com)");
const PATIENCE: Duration = Duration::from_secs(15);

/// The MET Norway service.
#[derive(Debug, Clone)]
pub struct MetNorway {
    server: String,
}

impl Default for MetNorway {
    fn default() -> Self {
        Self { server: SERVER.into() }
    }
}

#[derive(Deserialize)]
struct Answer {
    properties: Properties,
}

#[derive(Deserialize)]
struct Properties {
    timeseries: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    time: Timestamp,
    data: Data,
}

#[derive(Deserialize)]
struct Data {
    instant: Instant,
    next_1_hours: Option<Period>,
    next_6_hours: Option<Period>,
    next_12_hours: Option<Period>,
}

#[derive(Deserialize)]
struct Instant {
    details: Details,
}

#[derive(Deserialize)]
struct Details {
    air_temperature: f64,
}

#[derive(Deserialize)]
struct Period {
    summary: Summary,
}

#[derive(Deserialize)]
struct Summary {
    symbol_code: String,
}

/// Reads a code such as "lightrainshowers_day". None for one that did not exist when this was written.
fn sky(code: &str) -> Option<Sky> {
    let name = code.split('_').next().unwrap_or(code);
    Some(match name {
        "clearsky" => Sky::Clear,
        "fair" | "partlycloudy" => Sky::PartlyCloudy,
        "cloudy" => Sky::Cloudy,
        "fog" => Sky::Fog,
        _ if name.ends_with("thunder") => Sky::Thunder,
        _ if name.contains("snow") => Sky::Snow,
        _ if name.contains("sleet") => Sky::Sleet,
        _ if name.starts_with("heavyrain") => Sky::HeavyRain,
        _ if name.starts_with("lightrain") => Sky::LightRain,
        _ if name.starts_with("rain") => Sky::Rain,
        _ => return None,
    })
}

impl Entry {
    fn step(self) -> Option<WeatherStep> {
        let period = self.data.next_1_hours.or(self.data.next_6_hours).or(self.data.next_12_hours)?;
        let code = period.summary.symbol_code;
        let celsius = self.data.instant.details.air_temperature;
        Some(WeatherStep { at: self.time, sky: sky(&code)?, is_night: code.ends_with("_night"), celsius })
    }
}

fn text(headers: &HeaderMap, name: HeaderName) -> Option<String> {
    headers.get(name)?.to_str().ok().map(Into::into)
}

impl WeatherSource for MetNorway {
    async fn read(&self, town: &Town, stamp: Option<&str>) -> Result<WeatherAnswer, WeatherError> {
        let failed = |_: reqwest::Error| WeatherError::Unreachable;
        let client = Client::builder().user_agent(AGENT).redirect(Policy::none()).timeout(PATIENCE).build().map_err(failed)?;
        let (latitude, longitude) = town.degrees();
        let query = [("lat", format!("{latitude:.2}")), ("lon", format!("{longitude:.2}"))];
        let mut request = client.get(format!("{}/weatherapi/locationforecast/2.0/compact", self.server)).query(&query);
        if let Some(stamp) = stamp {
            request = request.header(IF_MODIFIED_SINCE, stamp);
        }
        let response = request.send().await.map_err(failed)?;
        let expires = text(response.headers(), EXPIRES).and_then(|date| rfc2822::parse(&date).ok()).map(|date| date.timestamp());
        let stamp = text(response.headers(), LAST_MODIFIED);
        match response.status() {
            StatusCode::OK | StatusCode::NON_AUTHORITATIVE_INFORMATION => {}
            StatusCode::NOT_MODIFIED => return Ok(WeatherAnswer { forecast: None, stamp, expires }),
            StatusCode::FORBIDDEN | StatusCode::TOO_MANY_REQUESTS => return Err(WeatherError::Busy),
            _ => return Err(WeatherError::Unreachable),
        }
        let answer: Answer = response.json().await.map_err(failed)?;
        let steps: Vec<_> = answer.properties.timeseries.into_iter().filter_map(Entry::step).collect();
        if steps.is_empty() {
            return Err(WeatherError::Unreachable);
        }
        Ok(WeatherAnswer { forecast: Some(Forecast { steps }), stamp, expires })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::TcpListener, task::JoinHandle};

    const BODY: &str = r#"{"properties":{"timeseries":[
        {"time":"2026-12-28T00:00:00Z","data":{"instant":{"details":{"air_temperature":9.8,"wind_speed":3.8}},"next_12_hours":{"summary":{"symbol_code":"cloudy"}},"next_1_hours":{"summary":{"symbol_code":"lightrainshowers_night"}}}},
        {"time":"2026-12-30T06:00:00Z","data":{"instant":{"details":{"air_temperature":-1.0}},"next_6_hours":{"summary":{"symbol_code":"snow"}}}},
        {"time":"2026-12-31T06:00:00Z","data":{"instant":{"details":{"air_temperature":2.0}}}}]}}"#;

    /// Answers one request and returns its text.
    async fn serve(status: &'static str, body: &'static str) -> (MetNorway, JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        let request = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let (mut text, mut buffer) = (String::new(), [0; 1024]);
            while !text.contains("\r\n\r\n") {
                let count = stream.read(&mut buffer).await.unwrap();
                text.push_str(&String::from_utf8_lossy(&buffer[..count]));
            }
            let headers = "expires: Mon, 28 Dec 2026 00:58:44 GMT\r\nlast-modified: Mon, 28 Dec 2026 00:28:31 GMT\r\nconnection: close";
            // An answer without news has no body, not even its length.
            let length = if status.starts_with("304") { String::new() } else { format!("content-length: {}\r\n", body.len()) };
            stream.write_all(format!("HTTP/1.1 {status}\r\n{length}{headers}\r\n\r\n{body}").as_bytes()).await.unwrap();
            text
        });
        (MetNorway { server }, request)
    }

    fn town() -> Town {
        Town::new("Nowhere", 20.967_37, -89.592_586).unwrap()
    }

    #[tokio::test]
    async fn only_rounded_coordinates_are_sent() {
        let (source, request) = serve("200 OK", BODY).await;
        let answer = source.read(&town(), None).await.unwrap();
        let request = request.await.unwrap();
        assert!(request.starts_with("GET /weatherapi/locationforecast/2.0/compact?lat=20.97&lon=-89.59 HTTP/1.1"), "{request}");
        assert!(request.contains("Kaleido/") && !request.contains("Nowhere") && !request.contains("if-modified-since"));
        let steps = answer.forecast.unwrap().steps;
        assert_eq!(steps.iter().map(|step| (step.sky, step.is_night, step.celsius)).collect::<Vec<_>>(), [(Sky::LightRain, true, 9.8), (Sky::Snow, false, -1.0)]);
        assert_eq!(answer.expires, Some("2026-12-28T00:58:44Z".parse().unwrap()));
        assert_eq!(answer.stamp.as_deref(), Some("Mon, 28 Dec 2026 00:28:31 GMT"));
    }

    #[tokio::test]
    async fn a_known_forecast_is_not_sent_again() {
        let (source, request) = serve("304 Not Modified", "").await;
        let answer = source.read(&town(), Some("Mon, 28 Dec 2026 00:28:31 GMT")).await.unwrap();
        assert!(answer.forecast.is_none() && answer.expires.is_some());
        assert!(request.await.unwrap().contains("if-modified-since: Mon, 28 Dec 2026 00:28:31 GMT"));
    }

    #[tokio::test]
    async fn being_too_eager_and_being_offline_are_different() {
        for (status, body, expected) in [
            ("429 Too Many Requests", "", WeatherError::Busy), ("403 Forbidden", "", WeatherError::Busy),
            ("500 Internal Server Error", "", WeatherError::Unreachable), ("302 Found", "", WeatherError::Unreachable),
            ("200 OK", "<html>", WeatherError::Unreachable), ("200 OK", r#"{"properties":{"timeseries":[]}}"#, WeatherError::Unreachable),
        ] {
            let (source, _request) = serve(status, body).await;
            assert_eq!(source.read(&town(), None).await, Err(expected), "{status}");
        }
    }

    #[test]
    fn every_kind_of_sky_is_read() {
        for (code, expected) in [
            ("clearsky_day", Sky::Clear), ("fair_polartwilight", Sky::PartlyCloudy), ("partlycloudy_night", Sky::PartlyCloudy), ("cloudy", Sky::Cloudy),
            ("fog", Sky::Fog), ("rain", Sky::Rain), ("rainshowers_day", Sky::Rain), ("heavyrain", Sky::HeavyRain), ("lightsleetshowers_day", Sky::Sleet),
            ("heavysnow", Sky::Snow), ("lightssnowshowersandthunder_day", Sky::Thunder), ("heavyrainandthunder", Sky::Thunder),
        ] {
            assert_eq!(sky(code), Some(expected), "{code}");
        }
        assert_eq!(sky("frogs"), None);
    }
}
