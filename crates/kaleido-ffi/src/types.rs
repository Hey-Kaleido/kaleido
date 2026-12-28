//! Restates domain types for UniFFI so the domain never depends on it.
use jiff::Timestamp;
use kaleido_domain::{Browser, BrowserAction, MusicService, SavedMusic, Release, AppMatch, AppRole, Call, CallAction, LyricLine, Lyrics, Studio, StudioAction, ChatMessage, Theme, Sky, Town, WeatherReport, WeatherSpan, WeatherStep, Wallpaper, WallpaperMoment, Widget, WidgetKind, VolumeChange, Clip, SpeechSettings, Appearance, SearchPlace, SystemTool, BrainProvider, BrainSettings, Reply, DayMosaic, Module, PieceKind, Notice, NoticeKind, MediaKind, MediaReading, Meeting, NowPlaying, Todo, AgentAsk, AgentDecision, AgentKind, AgentQuestion, AgentSession, AgentStatus, TimerState, AppRule, AwakeReason, AwakeSpan, AwakeState, Command, MissingDetail, MusicAction, Repeat, PillFocus, Settings, When, WorkHours};

uniffi::custom_type!(Timestamp, i64, {
    remote,
    lower: |timestamp| timestamp.as_second(),
    try_lift: |seconds| Ok(Timestamp::from_second(seconds)?),
});

#[uniffi::remote(Enum)]
pub enum AwakeSpan {
    Indefinite,
    Minutes(u32),
    UntilMinute(u16),
}

#[uniffi::remote(Enum)]
pub enum AwakeReason {
    Manual { until: Option<Timestamp> },
    App { name: String },
    WorkHours,
    Agents,
}

#[uniffi::remote(Record)]
pub struct AwakeState {
    pub reasons: Vec<AwakeReason>,
    pub presence_active: bool,
}

#[uniffi::remote(Record)]
pub struct AppRule {
    pub app_id: String,
    pub name: String,
}

#[uniffi::remote(Record)]
pub struct WorkHours {
    pub weekdays: Vec<u8>,
    pub start_minute: u16,
    pub end_minute: u16,
}

#[uniffi::remote(Record)]
pub struct Settings {
    pub keep_display_awake: bool,
    pub last_span: AwakeSpan,
    pub presence_enabled: bool,
    pub presence_idle_seconds: u32,
    pub app_rules_enabled: bool,
    pub app_rules: Vec<AppRule>,
    pub work_hours_enabled: bool,
    pub work_hours: WorkHours,
    pub agents_keep_awake: bool,
    pub name: String,
    pub modules: Vec<Module>,
    pub daily_brief: bool,
    pub sounds: bool,
    pub span_minutes: Vec<u32>,
    pub until_minute: u16,
    pub extend_minutes: u32,
    pub awake_shortcut: bool,
    pub microphone_shortcut: bool,
    pub shows_downloads: bool,
    pub checks_updates: bool,
    pub talk_with_right_option: bool,
    pub brain: BrainSettings,
    pub speech: SpeechSettings,
    pub keeps_clips: bool,
    pub discord_app_id: String,
    pub shows_lyrics: bool,
    pub follows_studio: bool,
    pub studio_port: u16,
    pub chat_channel: String,
    pub theme: Theme,
    pub widgets: Vec<Widget>,
    pub wallpaper: Wallpaper,
    pub saved_music: Vec<SavedMusic>,
    pub town: Option<Town>,
}

#[uniffi::remote(Record)]
pub struct SavedMusic {
    pub uri: String,
    pub title: String,
    pub cover: String,
}

#[uniffi::remote(Enum)]
pub enum Browser {
    Safari,
    Chrome,
    Edge,
    Brave,
    Vivaldi,
    Firefox,
}

#[uniffi::remote(Enum)]
pub enum BrowserAction {
    NewTab,
    PrivateWindow,
    Reload,
    Back,
    Forward,
    CloseTab,
    CopyAddress,
    FindTab { name: String },
    Open { address: String },
    Search { query: String },
}

#[uniffi::remote(Enum)]
pub enum MusicService {
    Spotify,
    AppleMusic,
}

#[uniffi::remote(Enum)]
pub enum BrainProvider {
    Off,
    OnDevice,
    Claude,
    ClaudeCode,
    Compatible,
}

#[uniffi::remote(Record)]
pub struct BrainSettings {
    pub provider: BrainProvider,
    pub claude_model: String,
    pub address: String,
    pub compatible_model: String,
}

#[uniffi::remote(Enum)]
pub enum Reply {
    Say { text: String, aloud: bool },
    Propose { command: Command },
    Plan { commands: Vec<Command> },
}

#[uniffi::remote(Enum)]
pub enum Module {
    Today,
    Music,
    Focus,
    Presence,
    Agents,
}

#[uniffi::remote(Enum)]
pub enum PieceKind {
    Focus,
    Todo,
    Agent,
    Meeting,
}

#[uniffi::remote(Record)]
pub struct DayMosaic {
    pub starts_at: Timestamp,
    pub pieces: Vec<PieceKind>,
    pub is_today: bool,
    pub is_ahead: bool,
}

#[uniffi::remote(Record)]
pub struct When {
    pub at: Timestamp,
    pub has_time: bool,
}

#[uniffi::remote(Enum)]
pub enum MusicAction {
    Play,
    Pause,
    Next,
    Previous,
    Shuffle,
    InOrder,
    Repeat,
    PlayOnce,
    Favorite,
}

#[uniffi::remote(Enum)]
pub enum Repeat {
    Daily,
    Days { days: Vec<u8> },
    Weekly,
    Monthly,
}

#[uniffi::remote(Enum)]
pub enum MissingDetail {
    Title,
    Time,
}

#[uniffi::remote(Enum)]
pub enum Command {
    CreateReminder { title: String, when: Option<When>, repeats: Option<Repeat> },
    CreateEvent { title: String, start: Timestamp, end: Timestamp, repeats: Option<Repeat> },
    StartAwake { span: AwakeSpan },
    StopAwake,
    StartTimer { minutes: u32 },
    StopTimer,
    Music { action: MusicAction, service: Option<MusicService> },
    NameSong,
    Browser { action: BrowserAction, browser: Option<Browser> },
    PlayMusic { query: String, service: Option<MusicService> },
    Call { action: CallAction },
    Studio { action: StudioAction },
    ShowLyrics,
    SetAppVolume { name: String, change: VolumeChange },
    ShowMixer,
    ShowChat { on: bool },
    SetTheme { theme: Theme },
    ShowControls,
    SetWidget { kind: WidgetKind, on: bool },
    ShowDesktop,
    ShowClips,
    Count { from: u32, to: u32 },
    ShowDay,
    ShowWeather,
    System { tool: SystemTool },
    Show { text: String },
    AskAboutClipboard,
    Help,
    Incomplete { missing: MissingDetail },
    Unknown,
}

#[uniffi::remote(Enum)]
pub enum SearchPlace {
    Web,
    YouTube,
    Maps,
    Files,
}

#[uniffi::remote(Enum)]
pub enum Appearance {
    Light,
    Dark,
}

#[uniffi::remote(Enum)]
pub enum SystemTool {
    OpenApp { name: String, role: Option<AppRole> },
    QuitApp { name: String, role: Option<AppRole> },
    OpenSite { address: String },
    Search { place: SearchPlace, query: String },
    SetVolume { percent: u8 },
    ChangeVolume { points: i8 },
    Mute { on: bool },
    MuteMicrophone { on: bool },
    SetAppearance { look: Appearance },
    SetWifi { on: bool },
    OpenBluetooth,
    SleepDisplay,
    Screenshot,
    RecordScreen { on: bool },
    ReadScreen,
    PickColor,
    RunShortcut { name: String },
    CreateNote { text: String },
    DraftMail { text: String },
    Battery,
    Storage,
    Load,
}

#[uniffi::remote(Enum)]
pub enum PillFocus {
    AgentNeedsYou,
    OnAir,
    Meeting,
    Call,
    Timer,
    Downloading,
    Music,
    AgentsWorking,
    Awake,
    Idle,
}

#[uniffi::remote(Enum)]
pub enum TimerState {
    Off,
    Running { ends_at: Timestamp, total_seconds: u32 },
    Paused { left_seconds: u32, total_seconds: u32 },
}

#[uniffi::remote(Enum)]
pub enum AgentKind {
    ClaudeCode,
    Codex,
    Cursor,
    Antigravity,
    OpenCode,
}

#[uniffi::remote(Enum)]
pub enum AgentStatus {
    Idle,
    Working,
    NeedsYou,
    InTerminal,
    Finished,
    Failed,
}

#[uniffi::remote(Record)]
pub struct AgentSession {
    pub id: String,
    pub kind: AgentKind,
    pub project: String,
    pub title: String,
    pub status: AgentStatus,
    pub detail: String,
    pub updated_at: Timestamp,
}

#[uniffi::remote(Record)]
pub struct AgentQuestion {
    pub text: String,
    pub options: Vec<String>,
    pub allows_many: bool,
}

#[uniffi::remote(Record)]
pub struct AgentAsk {
    pub id: u64,
    pub session_id: String,
    pub kind: AgentKind,
    pub project: String,
    pub title: String,
    pub tool: String,
    pub detail: String,
    pub always_rule: Option<String>,
    pub questions: Vec<AgentQuestion>,
}

#[uniffi::remote(Enum)]
pub enum AgentDecision {
    Allow,
    AllowAlways,
    Deny,
    Answer { answers: Vec<String> },
    AskInTerminal,
}

#[uniffi::remote(Enum)]
pub enum MediaKind {
    Browser,
    Player,
}

#[uniffi::remote(Record)]
pub struct MediaReading {
    pub app_id: String,
    pub title: String,
    pub artist: String,
    pub is_playing: bool,
    pub duration: f64,
    pub position: f64,
    pub measured_at: f64,
}

#[uniffi::remote(Record)]
pub struct NowPlaying {
    pub kind: MediaKind,
    pub reading: MediaReading,
}

#[uniffi::remote(Record)]
pub struct Meeting {
    pub id: String,
    pub title: String,
    pub start: Timestamp,
    pub end: Timestamp,
    pub is_all_day: bool,
    pub join_url: Option<String>,
}

#[uniffi::remote(Record)]
pub struct Todo {
    pub id: String,
    pub title: String,
    pub due: Option<Timestamp>,
    pub has_time: bool,
}

/// Orders reminders by due date; those without one go last.
#[uniffi::export]
pub fn sort_todos(mut todos: Vec<Todo>) -> Vec<Todo> {
    todos.sort_by_key(|todo| (todo.due.is_none(), todo.due));
    todos
}

#[uniffi::remote(Enum)]
pub enum NoticeKind {
    TimerFinished,
    AgentFinished,
    AgentFailed,
    AgentWaitsInTerminal,
}

#[uniffi::remote(Record)]
pub struct Notice {
    pub id: u64,
    pub kind: NoticeKind,
    pub source: String,
    pub subject: String,
    pub detail: String,
    pub at: Timestamp,
    pub is_seen: bool,
}

#[uniffi::remote(Enum)]
pub enum AppRole {
    Calendar,
    Browser,
    Mail,
    Music,
    Notes,
    Terminal,
    Files,
    Messages,
    Maps,
    Photos,
    Reminders,
    Calculator,
    SystemSettings,
    Store,
}

#[uniffi::remote(Enum)]
pub enum AppMatch {
    App { index: u32 },
    Default { role: AppRole },
    Several { indexes: Vec<u32> },
    Nothing,
}

#[uniffi::remote(Record)]
pub struct SpeechSettings {
    pub enabled: bool,
    pub voice: String,
    pub speed: u8,
}

#[uniffi::remote(Record)]
pub struct Clip {
    pub id: u64,
    pub text: String,
    pub at: Timestamp,
}

#[uniffi::remote(Enum)]
pub enum CallAction {
    Mute,
    Unmute,
    Deafen,
    Undeafen,
    Leave,
}

#[uniffi::remote(Record)]
pub struct Call {
    pub channel_id: String,
    pub channel: String,
    pub is_muted: bool,
    pub is_deafened: bool,
}

#[uniffi::remote(Enum)]
pub enum StudioAction {
    StartRecording,
    StopRecording,
    StartStream,
    StopStream,
}

#[uniffi::remote(Record)]
pub struct Studio {
    pub is_recording: bool,
    pub is_live: bool,
}

#[uniffi::remote(Record)]
pub struct LyricLine {
    pub at: f64,
    pub text: String,
}

#[uniffi::remote(Record)]
pub struct Lyrics {
    pub lines: Vec<LyricLine>,
    pub is_timed: bool,
}

#[uniffi::remote(Record)]
pub struct ChatMessage {
    pub id: String,
    pub login: String,
    pub author: String,
    pub color: u32,
    pub text: String,
}

#[uniffi::remote(Enum)]
pub enum Theme {
    Black,
    Graphite,
    Dusk,
    Ocean,
    Forest,
    Orchid,
}

#[uniffi::remote(Enum)]
pub enum VolumeChange {
    Set { percent: u8 },
    Move { points: i8 },
}

/// The new volume of an app that is at `current`, from 0 to 100.
#[uniffi::export]
pub fn changed_volume(change: VolumeChange, current: u8) -> u8 {
    change.apply(current)
}

/// Every look of the island, the default first.
#[uniffi::export]
pub fn all_themes() -> Vec<Theme> {
    Theme::ALL.into()
}

#[uniffi::remote(Enum)]
pub enum WidgetKind {
    Clock,
    Day,
    Music,
    Focus,
    Load,
    Week,
    Weather,
}

#[uniffi::remote(Record)]
pub struct Town {
    pub name: String,
    pub latitude: i32,
    pub longitude: i32,
}

#[uniffi::remote(Enum)]
pub enum Sky {
    Clear,
    PartlyCloudy,
    Cloudy,
    Fog,
    LightRain,
    Rain,
    HeavyRain,
    Sleet,
    Snow,
    Thunder,
}

#[uniffi::remote(Record)]
pub struct WeatherStep {
    pub at: Timestamp,
    pub sky: Sky,
    pub is_night: bool,
    pub celsius: f64,
}

#[uniffi::remote(Record)]
pub struct WeatherSpan {
    pub sky: Sky,
    pub low: f64,
    pub high: f64,
}

#[uniffi::remote(Record)]
pub struct WeatherReport {
    pub now: WeatherStep,
    pub ahead: Vec<WeatherStep>,
    pub day: WeatherSpan,
    pub tomorrow: Option<WeatherSpan>,
    pub wet: Option<WeatherStep>,
}

#[uniffi::remote(Record)]
pub struct Widget {
    pub kind: WidgetKind,
    pub x: i32,
    pub y: i32,
}

#[uniffi::remote(Enum)]
pub enum Wallpaper {
    System,
    Lights,
    Picture(String),
    Movie(String),
}

#[uniffi::remote(Record)]
pub struct WallpaperMoment {
    pub is_covered: bool,
    pub saves_power: bool,
    pub reduces_motion: bool,
}

#[uniffi::remote(Record)]
pub struct Release {
    pub version: String,
    pub notes: String,
    pub file: String,
    pub size: u64,
    pub sha256: String,
}
