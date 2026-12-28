use jiff::{Timestamp, ZonedDateTime};
use std::{collections::HashSet, path::Path};
use kaleido_domain::{BrainSettings, Call, CallAction, ChatMessage, Forecast, Questionnaire, Journal, Lyrics, Prompt, Release, SavedMusic, Settings, SongQuery, Studio, StudioAction, Town};

/// Tells the time in the user's time zone.
pub trait Clock {
    /// The current moment.
    fn now(&self) -> ZonedDateTime;
}

/// Prevents the computer from sleeping.
pub trait SleepGuard {
    /// Replaces any previous hold.
    fn hold(&self, keep_display_awake: bool);
    /// Lets the computer sleep again.
    fn release(&self);
}

/// Makes chat apps see the user as active.
pub trait PresenceKeeper {
    /// Whether the system allows simulated input.
    fn is_authorized(&self) -> bool;
    /// Time since the last real or simulated input.
    fn seconds_since_input(&self) -> f64;
    /// Simulates the smallest possible input.
    fn nudge(&self);
}

/// Lists open applications.
pub trait RunningApps {
    /// Identifiers comparable with `AppRule::app_id`.
    fn ids(&self) -> HashSet<String>;
}

/// Persists preferences.
pub trait SettingsStore {
    /// Saved settings, or defaults when none are readable.
    fn load(&self) -> Settings;
    /// Overwrites the saved settings.
    fn save(&self, settings: &Settings);
}

/// Persists what got done.
pub trait JournalStore {
    /// Saved journal, or an empty one when none is readable.
    fn load_journal(&self) -> Journal;
    /// Overwrites the saved journal.
    fn save_journal(&self, journal: &Journal);
}

/// Why a question was not answered. Never carries the key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrainError {
    /// No provider, model or safe address is set.
    NotReady,
    /// The key was refused.
    BadKey,
    /// The agent that should answer is not installed.
    NoAgent,
    /// The agent that should answer has no session.
    SignedOut,
    /// The account has no credit or reached its limit.
    LimitReached,
    /// The model or address does not exist.
    NotFound,
    /// The server could not be reached in time.
    Unreachable,
    /// The model declined to answer.
    Declined,
    /// The question does not fit in what the model can read at once.
    TooLong,
    /// Anything else, in the server's own words.
    Failed(String),
}

/// Answers questions with a language model.
pub trait Brain {
    /// Sends the prompt to its host, and nowhere else, and returns the text.
    fn complete(&self, prompt: &Prompt, key: &str) -> impl Future<Output = Result<String, BrainError>> + Send;
    /// Lists the models the key can use, which also proves that it works.
    fn models(&self, settings: &BrainSettings, key: &str) -> impl Future<Output = Result<Vec<String>, BrainError>> + Send;
}

/// A language model that runs on this computer and sends nothing anywhere.
pub trait LocalModel {
    /// Fills in a form, from one to `most` times, each with one answer per field and in order. None when it cannot.
    fn fill(&self, form: &Questionnaire) -> impl Future<Output = Option<Vec<Vec<String>>>> + Send;
    /// Answers a question in its own words, following the instructions and the recent turns of the prompt.
    fn write(&self, prompt: &Prompt) -> impl Future<Output = Result<String, BrainError>> + Send;
}

/// Why a chat app could not be reached or did not obey.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallError {
    /// The chat app is not open.
    NotRunning,
    /// The user has not allowed the connection, or withdrew it.
    NotAllowed,
    /// The chat app does not know this application.
    UnknownApp,
    /// It did not answer in time.
    Unreachable,
    /// Anything else, in its own words.
    Failed(String),
}

impl CallError {
    /// Whether it solves itself: a closed chat app is normal, anything else needs the user.
    pub fn is_passing(&self) -> bool {
        matches!(self, Self::NotRunning | Self::Unreachable)
    }
}

/// Learns what happens in the user's calls. Called from any thread.
pub trait CallObserver: Send + Sync {
    /// The user joined, left or changed something; none outside a call.
    fn call_changed(&self, call: Option<Call>);
    /// The permission to reconnect was renewed; keep it as a secret and forget the previous one.
    fn permit_changed(&self, permit: String);
    /// The connection ended.
    fn call_link_closed(&self);
}

/// Acts on the call the user is in.
pub trait CallLink {
    /// Asks the chat app to do it.
    fn act(&self, action: CallAction) -> impl Future<Output = Result<(), CallError>> + Send;
}

/// Why the words of a song could not be looked up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LyricsError {
    /// Too many questions in a short time; wait before asking again.
    Busy,
    /// The service could not be reached or did not make sense.
    Unreachable,
}

/// Finds the words of a song.
pub trait LyricsSource {
    /// Sends only what the query holds. None when nobody has written them down, or the song has no words.
    fn find(&self, song: &SongQuery) -> impl Future<Output = Result<Option<Lyrics>, LyricsError>> + Send;
}

/// Why the weather did not arrive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherError {
    /// Too many questions; wait a long time before asking again.
    Busy,
    /// The service could not be reached or did not make sense.
    Unreachable,
}

/// What a weather service answers.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WeatherAnswer {
    /// The forecast; none when it is still the one that was already known.
    pub forecast: Option<Forecast>,
    /// Mark to send with the next question.
    pub stamp: Option<String>,
    /// There is nothing new before this moment.
    pub expires: Option<Timestamp>,
}

/// Knows the weather.
pub trait WeatherSource {
    /// Sends only the coordinates of the town, never its name, and the stamp of the last answer.
    fn read(&self, town: &Town, stamp: Option<&str>) -> impl Future<Output = Result<WeatherAnswer, WeatherError>> + Send;
}

/// Why something from Spotify could not be looked up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicLookupError {
    /// Spotify does not know it, or it is private.
    Missing,
    /// The service could not be reached or did not make sense.
    Unreachable,
}

/// Tells the title and the picture of something public on Spotify, without an account.
pub trait MusicLookup {
    /// Sends only the public address of `uri`.
    fn find(&self, uri: &str) -> impl Future<Output = Result<SavedMusic, MusicLookupError>> + Send;
}

/// Why the studio app could not be reached or did not obey.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StudioError {
    /// It is not open, or does not accept connections.
    NotRunning,
    /// The password is missing or wrong.
    WrongPassword,
    /// It did not answer in time.
    Unreachable,
    /// Anything else, in its own words.
    Failed(String),
}

/// Learns what the studio app is doing. Called from any thread.
pub trait StudioObserver: Send + Sync {
    /// A recording or a stream started or ended.
    fn studio_changed(&self, studio: Studio);
    /// The connection ended.
    fn studio_link_closed(&self);
}

/// Acts on the studio app.
pub trait StudioLink {
    /// Asks the studio app to do it.
    fn act(&self, action: StudioAction) -> impl Future<Output = Result<(), StudioError>> + Send;
}

/// Why a chat could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatError {
    /// No channel has that name.
    NoChannel,
    /// The service did not answer.
    Unreachable,
}

/// Learns what a chat says. Called from any thread.
pub trait ChatObserver: Send + Sync {
    /// The chat looks different. Carries everything kept, oldest first.
    fn chat_changed(&self, messages: Vec<ChatMessage>);
    /// The connection ended.
    fn chat_link_closed(&self);
}

/// Why the natural voice did not speak or was not installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceError {
    /// It is not installed, or does not know that voice or language.
    NotReady,
    /// The files could not be downloaded.
    Unreachable,
    /// A file is not what it should be.
    Damaged,
    /// The files could not be saved or erased.
    NoRoom,
    /// The user stopped the download.
    Cancelled,
}

/// Learns how a download goes. Called from any thread.
pub trait VoicePackObserver: Send + Sync {
    /// Receives how much is done, from 0 to 1, and says whether to go on.
    fn voice_progress(&self, fraction: f64) -> bool;
}

/// Turns text into sound on this computer.
pub trait VoiceMaker {
    /// Returns mono samples from -1 to 1. Takes a moment, so never call it from the main thread. One is the normal speed.
    fn say(&self, text: &str, language: &str, voice: &str, speed: f32) -> Result<Vec<f32>, VoiceError>;
}

/// Why a new version was not found or downloaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateError {
    /// Too many questions; wait before asking again.
    Busy,
    /// The place where versions are published could not be reached.
    Unreachable,
    /// The file is not what was published.
    Damaged,
    /// The file could not be saved.
    NoRoom,
    /// The user stopped the download.
    Cancelled,
}

/// Learns how the download of a version goes. Called from any thread.
pub trait UpdateObserver: Send + Sync {
    /// Receives how much is done, from 0 to 1, and says whether to go on.
    fn update_progress(&self, fraction: f64) -> bool;
}

/// Finds and downloads published versions of the app. It never installs them.
pub trait ReleaseSource {
    /// The newest version, only when it is newer than `current` and has a file called `file`. Sends nothing about the user.
    fn newer(&self, current: &str, file: &str) -> impl Future<Output = Result<Option<Release>, UpdateError>> + Send;
    /// Saves the file in `place`, which only exists afterwards if it is exactly what was published.
    fn download(&self, release: &Release, place: &Path, observer: &dyn UpdateObserver) -> impl Future<Output = Result<(), UpdateError>> + Send;
}
