//! What plays, from the media controls of Windows. Every player that shows there works.
use super::use_com;
use crate::ports::{Player, PlayerOrder, Refusal};
use kaleido_domain::{MediaReading, MusicAction, MusicService, pick_media};
use std::time::{SystemTime, UNIX_EPOCH};
use windows::{
    Media::{Control::{GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Sessions, GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status}, MediaPlaybackAutoRepeatMode},
    Storage::Streams::DataReader,
    core::Result,
};

/// Ticks of Windows in a second.
const TICKS: f64 = 10_000_000.0;
/// Seconds from 1601, where Windows starts to count, to 1970.
const EPOCH: f64 = 11_644_473_600.0;
/// Firefox gives a number instead of its name.
const FIREFOX: &str = "308046B0AF4A39CB";
const BIGGEST_COVER: u64 = 8_000_000;

/// The media controls of Windows.
pub struct Media;

fn sessions() -> Result<Sessions> {
    use_com();
    Sessions::RequestAsync()?.join()
}

fn is_playing(session: &Session) -> bool {
    session.GetPlaybackInfo().and_then(|info| info.PlaybackStatus()).is_ok_and(|status| status == Status::Playing)
}

/// The session that matches the domain priority rule, or else the one Windows would control.
fn current() -> Option<Session> {
    let sessions = sessions().ok()?;
    let all: Vec<Session> = sessions.GetSessions().ok().map(|list| list.into_iter().collect()).unwrap_or_default();
    let readings: Vec<(usize, MediaReading)> = all.iter().enumerate().filter_map(|(index, session)| Some((index, read_session(session)?))).collect();
    if let Some(best) = pick_media(readings.iter().map(|(_, reading)| reading.clone()))
        && let Some((index, _)) = readings.iter().find(|(_, reading)| reading.app_id == best.reading.app_id && reading.is_playing == best.reading.is_playing)
    {
        return all.into_iter().nth(*index);
    }
    sessions.GetCurrentSession().ok()
}

fn session_of(service: Option<MusicService>) -> Option<Session> {
    let Some(service) = service else { return current() };
    let name = match service {
        MusicService::Spotify => "spotify",
        MusicService::AppleMusic => "applemusic",
    };
    let all = sessions().ok()?.GetSessions().ok()?;
    all.into_iter().find(|session| session.SourceAppUserModelId().is_ok_and(|id| id.to_string_lossy().to_lowercase().contains(name)))
}

fn read_session(session: &Session) -> Option<MediaReading> {
    let about = session.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
    let id = session.SourceAppUserModelId().ok()?.to_string_lossy();
    let times = session.GetTimelineProperties().ok();
    let seconds = |ticks: Result<windows::Foundation::TimeSpan>| ticks.map_or(0.0_f64, |span| span.duration as f64 / TICKS);
    let start = times.as_ref().map_or(0.0, |times| seconds(times.StartTime()));
    let measured = times.as_ref().and_then(|times| times.LastUpdatedTime().ok()).map(|at| at.universal_time as f64 / TICKS - EPOCH);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64();
    Some(MediaReading {
        app_id: if id.starts_with(FIREFOX) { "Firefox".into() } else { id },
        title: about.Title().ok()?.to_string_lossy(),
        artist: about.Artist().map(|artist| artist.to_string_lossy()).unwrap_or_default(),
        is_playing: is_playing(session),
        duration: times.as_ref().map_or(0.0, |times| (seconds(times.EndTime()) - start).max(0.0)),
        position: times.as_ref().map_or(0.0, |times| (seconds(times.Position()) - start).max(0.0)),
        // Players that never told the time leave a date of centuries ago.
        measured_at: measured.filter(|at| *at > 0.0).unwrap_or(now),
    })
}

fn read() -> Option<MediaReading> {
    let sessions = sessions().ok()?;
    let all: Vec<MediaReading> = sessions.GetSessions().ok().map(|list| list.into_iter().filter_map(|session| read_session(&session)).collect()).unwrap_or_default();
    pick_media(all).map(|media| media.reading).or_else(|| read_session(&sessions.GetCurrentSession().ok()?))
}

fn cover() -> Result<Vec<u8>> {
    let session = current().ok_or_else(windows::core::Error::empty)?;
    let stream = session.TryGetMediaPropertiesAsync()?.join()?.Thumbnail()?.OpenReadAsync()?.join()?;
    let size = stream.Size()?.min(BIGGEST_COVER) as u32;
    let reader = DataReader::CreateDataReader(&stream)?;
    reader.LoadAsync(size)?.join()?;
    let mut bytes = vec![0; size as usize];
    reader.ReadBytes(&mut bytes)?;
    Ok(bytes)
}

fn send(session: &Session, order: PlayerOrder) -> Result<Option<bool>> {
    use MediaPlaybackAutoRepeatMode as Again;
    let asked = match order {
        PlayerOrder::Toggle => session.TryTogglePlayPauseAsync(),
        PlayerOrder::Seek(second) => session.TryChangePlaybackPositionAsync((second * TICKS) as i64),
        PlayerOrder::Do(MusicAction::Play) => session.TryPlayAsync(),
        PlayerOrder::Do(MusicAction::Pause) => session.TryPauseAsync(),
        PlayerOrder::Do(MusicAction::Next) => session.TrySkipNextAsync(),
        PlayerOrder::Do(MusicAction::Previous) => session.TrySkipPreviousAsync(),
        PlayerOrder::Do(MusicAction::Shuffle) => session.TryChangeShuffleActiveAsync(true),
        PlayerOrder::Do(MusicAction::InOrder) => session.TryChangeShuffleActiveAsync(false),
        PlayerOrder::Do(MusicAction::Repeat) => session.TryChangeAutoRepeatModeAsync(Again::List),
        PlayerOrder::Do(MusicAction::PlayOnce) => session.TryChangeAutoRepeatModeAsync(Again::None),
        PlayerOrder::Do(MusicAction::Favorite) => return Ok(None),
    };
    asked?.join().map(Some)
}

impl Player for Media {
    fn read(&self) -> Option<MediaReading> {
        read()
    }
    fn cover(&self) -> Option<Vec<u8>> {
        cover().ok().filter(|bytes| !bytes.is_empty())
    }
    fn send(&self, order: PlayerOrder, service: Option<MusicService>) -> std::result::Result<(), Refusal> {
        let session = session_of(service).ok_or(Refusal::NoPlayer)?;
        match send(&session, order)? {
            Some(true) => Ok(()),
            Some(false) => Err(Refusal::Failed),
            None => Err(Refusal::Unsupported),
        }
    }
}
