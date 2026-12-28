//! What plays, with MPRIS: the interface that every player and browser of Linux offers.
use super::bus;
use crate::ports::{Player, PlayerOrder, Refusal};
use kaleido_domain::{MediaReading, MusicAction, MusicService, pick_media};
use kaleido_music::SpotifyPages;
use std::{collections::HashMap, fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};
use zbus::{blocking::{Proxy, fdo::DBusProxy}, zvariant::{ObjectPath, OwnedValue}};

const PREFIX: &str = "org.mpris.MediaPlayer2.";
const PLACE: &str = "/org/mpris/MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";
/// Time goes in millionths of a second.
const MICROS: f64 = 1_000_000.0;
const BIGGEST_COVER: u64 = 8_000_000;

/// Players that speak MPRIS.
pub struct Mpris;

type Facts = HashMap<String, OwnedValue>;

fn players() -> Vec<(String, Proxy<'static>)> {
    let Some(bus) = bus() else { return Vec::new() };
    let names = DBusProxy::new(bus).and_then(|proxy| Ok(proxy.list_names()?)).unwrap_or_default();
    // The relay of KDE repeats what a browser already says.
    let names = names.into_iter().map(|name| name.to_string()).filter(|name| name.starts_with(PREFIX) && !name.ends_with(".playerctld"));
    names.filter_map(|name| Some((name.clone(), Proxy::new(bus, name, PLACE, PLAYER).ok()?))).collect()
}

fn status(player: &Proxy) -> String {
    player.get_property("PlaybackStatus").unwrap_or_default()
}

fn read_player(name: &str, player: &Proxy) -> Option<MediaReading> {
    let facts: Facts = player.get_property("Metadata").ok()?;
    Some(MediaReading {
        app_id: name.to_owned(),
        title: text(&facts, "xesam:title")?,
        artist: artists(&facts),
        is_playing: status(player) == "Playing",
        duration: number(&facts, "mpris:length").unwrap_or_default() / MICROS,
        position: player.get_property::<i64>("Position").unwrap_or_default() as f64 / MICROS,
        measured_at: SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64(),
    })
}

/// The player that matches the domain priority rule, or else the first active one.
fn current() -> Option<(String, Proxy<'static>)> {
    let mut all = players();
    let readings: Vec<(usize, MediaReading)> = all.iter().enumerate().filter_map(|(index, (name, player))| Some((index, read_player(name, player)?))).collect();
    if let Some(best) = pick_media(readings.iter().map(|(_, reading)| reading.clone()))
        && let Some((index, _)) = readings.iter().find(|(_, reading)| reading.app_id == best.reading.app_id && reading.is_playing == best.reading.is_playing)
    {
        return Some(all.swap_remove(*index));
    }
    let at = all.iter().position(|(_, player)| status(player) == "Playing").or_else(|| all.iter().position(|(_, player)| status(player) == "Paused"))?;
    Some(all.swap_remove(at))
}

fn text(facts: &Facts, name: &str) -> Option<String> {
    facts.get(name)?.downcast_ref::<String>().ok()
}

fn number(facts: &Facts, name: &str) -> Option<f64> {
    let value = facts.get(name)?;
    // Each player chooses its own kind of number.
    value.downcast_ref::<i64>().map(|number| number as f64).or_else(|_| value.downcast_ref::<u64>().map(|number| number as f64)).ok()
}

fn artists(facts: &Facts) -> String {
    let names = facts.get("xesam:artist").and_then(|value| value.try_clone().ok()).and_then(|value| Vec::<String>::try_from(value).ok());
    names.unwrap_or_default().join(", ")
}

impl Player for Mpris {
    fn read(&self) -> Option<MediaReading> {
        let (name, player) = current()?;
        read_player(&name, &player)
    }
    fn cover(&self) -> Option<Vec<u8>> {
        let facts: Facts = current()?.1.get_property("Metadata").ok()?;
        let address = text(&facts, "mpris:artUrl")?;
        if let Some(path) = address.strip_prefix("file://") {
            let path = PathBuf::from(plain(path));
            return fs::metadata(&path).ok().filter(|file| file.is_file() && file.len() <= BIGGEST_COVER).and_then(|_| fs::read(path).ok());
        }
        // Only the picture servers of Spotify are ever asked: any program can write an address here.
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().ok()?;
        runtime.block_on(SpotifyPages::default().picture(&address))
    }
    fn send(&self, order: PlayerOrder, service: Option<MusicService>) -> Result<(), Refusal> {
        let (_, player) = match service {
            None => current().or_else(|| players().into_iter().next()),
            Some(MusicService::Spotify) => players().into_iter().find(|(name, _)| name.to_lowercase().contains("spotify")),
            Some(MusicService::AppleMusic) => return Err(Refusal::Unsupported),
        }.ok_or(Refusal::NoPlayer)?;
        let call = |method: &str| player.call_method(method, &()).map(drop).map_err(|_| Refusal::Failed);
        match order {
            PlayerOrder::Toggle => call("PlayPause"),
            PlayerOrder::Do(MusicAction::Play) => call("Play"),
            PlayerOrder::Do(MusicAction::Pause) => call("Pause"),
            PlayerOrder::Do(MusicAction::Next) => call("Next"),
            PlayerOrder::Do(MusicAction::Previous) => call("Previous"),
            PlayerOrder::Do(MusicAction::Shuffle) => player.set_property("Shuffle", true).map_err(|_| Refusal::Failed),
            PlayerOrder::Do(MusicAction::InOrder) => player.set_property("Shuffle", false).map_err(|_| Refusal::Failed),
            PlayerOrder::Do(MusicAction::Repeat) => player.set_property("LoopStatus", "Playlist").map_err(|_| Refusal::Failed),
            PlayerOrder::Do(MusicAction::PlayOnce) => player.set_property("LoopStatus", "None").map_err(|_| Refusal::Failed),
            PlayerOrder::Do(MusicAction::Favorite) => Err(Refusal::Unsupported),
            PlayerOrder::Seek(second) => {
                let facts: Facts = player.get_property("Metadata").map_err(|_| Refusal::Failed)?;
                let track = facts.get("mpris:trackid").ok_or(Refusal::Failed)?;
                // Some players write it as plain text.
                let track = track.downcast_ref::<ObjectPath>().map(|path| path.to_string()).or_else(|_| track.downcast_ref::<String>()).map_err(|_| Refusal::Failed)?;
                let track = ObjectPath::try_from(track).map_err(|_| Refusal::Failed)?;
                player.call_method("SetPosition", &(track, (second * MICROS) as i64)).map(drop).map_err(|_| Refusal::Failed)
            }
        }
    }
}

/// A path without the `%20` of addresses.
fn plain(path: &str) -> String {
    let (mut bytes, mut rest) = (Vec::with_capacity(path.len()), path.as_bytes());
    while let Some((first, after)) = rest.split_first() {
        let code = after.get(..2).filter(|_| *first == b'%').and_then(|digits| u8::from_str_radix(std::str::from_utf8(digits).ok()?, 16).ok());
        bytes.push(code.unwrap_or(*first));
        rest = if code.is_some() { &after[2..] } else { after };
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_become_paths() {
        assert_eq!([plain("/tmp/a%20b%C3%A9.png"), plain("/tmp/100%"), plain("/a%zz")], ["/tmp/a bé.png", "/tmp/100%", "/a%zz"]);
    }
}
