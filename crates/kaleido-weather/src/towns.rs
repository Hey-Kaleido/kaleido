//! Asks OpenStreetMap where a town is. Sends the name the user wrote, nothing else, and only when they press Return.
use super::{AGENT, PATIENCE};
use kaleido_application::WeatherError;
use kaleido_domain::Town;
use reqwest::{Client, StatusCode, redirect::Policy};
use serde::Deserialize;

const SERVER: &str = "https://nominatim.openstreetmap.org";
const MOST: &str = "5";

/// The search of OpenStreetMap.
#[derive(Debug, Clone)]
pub struct OpenStreetMap {
    server: String,
}

impl Default for OpenStreetMap {
    fn default() -> Self {
        Self { server: SERVER.into() }
    }
}

#[derive(Deserialize)]
struct Place {
    name: String,
    lat: String,
    lon: String,
    #[serde(default)]
    address: Address,
}

#[derive(Default, Deserialize)]
struct Address {
    state: Option<String>,
    country: Option<String>,
}

impl Place {
    /// With its region and country, because many towns share a name.
    fn town(self) -> Option<Town> {
        let mut parts = vec![self.name];
        for part in [self.address.state, self.address.country].into_iter().flatten() {
            if !parts.contains(&part) {
                parts.push(part);
            }
        }
        Town::new(&parts.join(", "), self.lat.parse().ok()?, self.lon.parse().ok()?)
    }
}

impl OpenStreetMap {
    /// Towns with that name, the best known first.
    pub async fn find(&self, name: &str) -> Result<Vec<Town>, WeatherError> {
        let failed = |_: reqwest::Error| WeatherError::Unreachable;
        let client = Client::builder().user_agent(AGENT).redirect(Policy::none()).timeout(PATIENCE).build().map_err(failed)?;
        let query = [("q", name), ("format", "jsonv2"), ("addressdetails", "1"), ("featureType", "settlement"), ("limit", MOST)];
        let response = client.get(format!("{}/search", self.server)).query(&query).send().await.map_err(failed)?;
        match response.status() {
            StatusCode::OK => {}
            StatusCode::FORBIDDEN | StatusCode::TOO_MANY_REQUESTS => return Err(WeatherError::Busy),
            _ => return Err(WeatherError::Unreachable),
        }
        let places: Vec<Place> = response.json().await.map_err(failed)?;
        let mut towns: Vec<Town> = Vec::new();
        for town in places.into_iter().filter_map(Place::town) {
            // The city and its municipality are two places with one name.
            if towns.iter().all(|known| known.name != town.name) {
                towns.push(town);
            }
        }
        Ok(towns)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::TcpListener};

    const BODY: &str = r#"[
        {"name":"Mérida","lat":"20.9670","lon":"-89.6237","address":{"state":"Yucatán","country":"México"}},
        {"name":"Mérida","lat":"20.9","lon":"-89.6","address":{"state":"Yucatán","country":"México"}},
        {"name":"Singapore","lat":"1.35","lon":"103.8","address":{"country":"Singapore"}},
        {"name":"Broken","lat":"north","lon":"0"}]"#;

    async fn ask(status: &'static str, body: &'static str) -> (Result<Vec<Town>, WeatherError>, String) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        let request = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let (mut text, mut buffer) = (String::new(), [0; 1024]);
            while !text.contains("\r\n\r\n") {
                let count = stream.read(&mut buffer).await.unwrap();
                text.push_str(&String::from_utf8_lossy(&buffer[..count]));
            }
            stream.write_all(format!("HTTP/1.1 {status}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len()).as_bytes()).await.unwrap();
            text
        });
        let answer = OpenStreetMap { server }.find("Mérida").await;
        (answer, request.await.unwrap())
    }

    #[tokio::test]
    async fn only_the_written_name_is_sent() {
        let (towns, request) = ask("200 OK", BODY).await;
        let names: Vec<_> = towns.unwrap().into_iter().map(|town| town.name).collect();
        assert_eq!(names, ["Mérida, Yucatán, México", "Singapore"]);
        assert!(request.starts_with("GET /search?q=M%C3%A9rida&format=jsonv2") && request.contains("Kaleido/"), "{request}");
        assert!(!request.to_lowercase().contains("accept-language"));
    }

    #[tokio::test]
    async fn an_answer_that_is_not_one_is_told() {
        assert_eq!(ask("200 OK", "[]").await.0, Ok(Vec::new()));
        assert_eq!(ask("429 Too Many Requests", "").await.0, Err(WeatherError::Busy));
        assert_eq!(ask("302 Found", "").await.0, Err(WeatherError::Unreachable));
    }
}
