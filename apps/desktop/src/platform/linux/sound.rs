//! Volume of the computer, of its microphone and of each app, with `pactl`: it speaks to PulseAudio and to PipeWire.
use super::run;
use crate::ports::{Loudness, Named, Refusal, Sound};
use serde_json::Value;

const SPEAKERS: &str = "@DEFAULT_SINK@";
const MICROPHONE: &str = "@DEFAULT_SOURCE@";

/// The sound server of the session.
pub struct Pulse;

fn ask(words: &[&str]) -> Option<Value> {
    serde_json::from_str(&run("pactl", &[&["--format=json"], words].concat()).ok()?).ok()
}

fn tell(words: &[&str]) -> Result<(), Refusal> {
    run("pactl", words).map(drop)
}

fn list(kind: &str) -> Vec<Value> {
    match ask(&["list", kind]) {
        Some(Value::Array(items)) => items,
        _ => Vec::new(),
    }
}

fn text(value: &Value) -> Option<String> {
    value.as_str().map(Into::into).filter(|text: &String| !text.is_empty())
}

fn default_of(name: &str) -> Option<String> {
    text(&ask(&["info"])?[name])
}

fn device(kind: &str, name: &str) -> Option<Value> {
    list(kind).into_iter().find(|device| device["name"] == name)
}

/// The loudest channel, from 0 to 1.
fn level(volume: &Value) -> f64 {
    let channels = volume.as_object().into_iter().flat_map(|channels| channels.values());
    let percent = |channel: &Value| channel["value_percent"].as_str()?.trim().trim_end_matches('%').parse::<f64>().ok();
    channels.filter_map(percent).fold(0.0, f64::max).min(100.0) / 100.0
}

fn percent(level: f64) -> String {
    format!("{:.0}%", level.clamp(0.0, 1.0) * 100.0)
}

/// The program that makes a sound, the same after it opens again.
fn source(stream: &Value) -> Option<Named> {
    let about = &stream["properties"];
    let id = text(&about["application.process.binary"]).or_else(|| text(&about["application.name"]))?;
    Some(Named { name: text(&about["application.name"]).unwrap_or_else(|| id.clone()), id })
}

fn sounding(streams: &[Value]) -> Vec<Named> {
    let mut apps: Vec<_> = streams.iter().filter(|stream| stream["corked"] != true).filter_map(source).collect();
    apps.sort_by(|one, other| one.id.cmp(&other.id));
    apps.dedup_by(|one, other| one.id == other.id);
    apps
}

fn yes(on: bool) -> &'static str {
    if on { "1" } else { "0" }
}

impl Sound for Pulse {
    fn loudness(&self) -> Option<Loudness> {
        let speakers = device("sinks", &default_of("default_sink_name")?)?;
        Some(Loudness { level: level(&speakers["volume"]), is_muted: speakers["mute"] == true })
    }
    fn set_level(&self, level: f64) -> Result<(), Refusal> {
        tell(&["set-sink-volume", SPEAKERS, &percent(level)])
    }
    fn mute(&self, on: bool) -> Result<(), Refusal> {
        tell(&["set-sink-mute", SPEAKERS, yes(on)])
    }
    fn is_microphone_muted(&self) -> Option<bool> {
        // Without a microphone the default one listens to the speakers.
        let name = default_of("default_source_name").filter(|name| !name.ends_with(".monitor"))?;
        Some(device("sources", &name)?["mute"] == true)
    }
    fn mute_microphone(&self, on: bool) -> Result<(), Refusal> {
        tell(&["set-source-mute", MICROPHONE, yes(on)])
    }
    fn outputs(&self) -> Vec<Named> {
        list("sinks").iter().filter_map(|sink| Some(Named { id: text(&sink["name"])?, name: text(&sink["description"])? })).collect()
    }
    fn output(&self) -> Option<String> {
        default_of("default_sink_name")
    }
    fn use_output(&self, id: &str) -> Result<(), Refusal> {
        tell(&["set-default-sink", id])
    }
    fn apps(&self) -> Vec<Named> {
        sounding(&list("sink-inputs"))
    }
    fn set_app_level(&self, id: &str, level: f64) -> Result<(), Refusal> {
        let mut result = Err(Refusal::Failed);
        for stream in list("sink-inputs").iter().filter(|stream| source(stream).is_some_and(|app| app.id == id)) {
            let index = stream["index"].as_u64().ok_or(Refusal::Failed)?.to_string();
            tell(&["set-sink-input-volume", &index, &percent(level)])?;
            result = Ok(());
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn what_pactl_says_is_understood() {
        assert_eq!(level(&json!({ "front-left": { "value_percent": "40%" }, "front-right": { "value_percent": "55%" } })), 0.55);
        assert_eq!([percent(0.555), percent(3.0)], ["56%", "100%"]);
        let stream = |name: &str, binary: &str, corked: bool| json!({ "corked": corked, "properties": { "application.name": name, "application.process.binary": binary } });
        let apps = sounding(&[stream("Firefox", "firefox", false), stream("Spotify", "spotify", true), stream("Firefox", "firefox", false)]);
        assert_eq!(apps, [Named { id: "firefox".into(), name: "Firefox".into() }]);
    }
}
