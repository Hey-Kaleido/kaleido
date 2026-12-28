//! Pure business rules shared by every Kaleido app. No I/O.
/// Calendar events and reminders.
pub mod agenda;
/// Coding agents and their requests.
pub mod agents;
/// Which app the user means.
pub mod apps;
/// Why the computer stays awake.
pub mod awake;
/// Questions for a language model.
pub mod brain;
/// Voice calls in chat apps.
pub mod call;
/// Everything a model may propose.
pub mod catalog;
/// Chat of a live stream.
pub mod chat;
/// What the user copied lately.
pub mod clips;
/// What the user can ask for.
pub mod command;
/// Widgets and the wallpaper.
pub mod desktop;
/// What the collapsed pill shows.
pub mod focus;
/// What got done each day.
pub mod journal;
/// Words of the song that plays.
pub mod lyrics;
/// What is playing.
pub mod media;
/// Files a browser is still writing.
pub mod downloads;
/// How an answer is drawn, without running anything a model writes.
pub mod drawing;
/// Volume of each app.
pub mod mixer;
/// News kept until dismissed.
pub mod notice;
mod thumbnail;
/// Pages of the open island.
pub mod pages;
mod parser;
/// How a request becomes a command: a model reasons first and Kaleido checks what it chose.
pub mod reason;
/// Published versions of the app.
pub mod release;
/// Preferences.
pub mod settings;
/// When answers are said out loud.
pub mod browser;
pub mod songs;
mod soul;
pub mod speech;
/// Drawings that every app shows the same.
pub mod shapes;
/// Recording and live streaming.
pub mod studio;
/// Looks of the island.
pub mod theme;
/// Countdown.
pub mod timer;
/// What the operating system can do on request.
pub mod tools;
/// The weather of the user's town.
pub mod weather;

pub use agenda::{EVENT_DAYS, Meeting, TODO_DAYS, Todo, find_call_link, in_meeting, next_meeting, remaining_today};
pub use agents::{AgentAsk, AgentBoard, AgentChange, AgentDecision, AgentEvent, AgentKind, AgentQuestion, AgentSession, AgentStatus};
pub use apps::{AppMatch, AppRole, match_app};
pub use awake::{AwakeReason, AwakeState};
pub use drawing::{Bar, Piece, draw};
pub use brain::{Answers, BrainProvider, BrainSettings, Conversation, FORGET_AFTER_SECONDS, Mind, Prompt, Question, Reply, AnswerShape, Turn};
pub use call::{Call, CallAction, call_app_id};
pub use chat::{ChatEvent, ChatLog, ChatMessage, chat_channel};
pub use clips::{Clip, Clips};
pub use command::{Command, CountTaste, HIGHEST_COUNT, MissingDetail, MusicAction, Repeat, When, count_taste, last_counted};
pub use desktop::{Wallpaper, WallpaperMoment, WidgetKind, wallpaper_moves};
pub use downloads::{download_name, overall_progress};
pub use focus::{PillFocus, PillInputs, pill_focus};
pub use journal::{DayMosaic, Journal, PieceKind};
pub use browser::{Browser, BrowserAction, pick_tab};
pub use songs::{MusicPlace, MusicService, SavedMusic, keep_music, matching_titles, music_places, pick_title, spotify_page, spotify_uri};
pub use lyrics::{LyricLine, Lyrics, SongQuery};
pub use media::{MediaKind, MediaReading, NowPlaying, pick_media};
pub use mixer::VolumeChange;
pub use notice::{Inbox, Notice, NoticeKind};
pub use thumbnail::video_thumbnail;
pub use pages::{Mood, MoodSigns, Page, mood, page_to_open, pages};
pub use parser::interpret;
pub use parser::steps::{Step, interpret_steps};
pub use parser::lexicon::{Language, languages};
pub use reason::{Accepts, Field, Questionnaire, Verdict};
pub use release::{Release, Version, is_look_due};
pub use settings::{AppRule, AwakeSpan, Module, Settings, WorkHours};
pub use speech::{SpeechMoment, SpeechSettings, spoken, without_reactions};
pub use shapes::{IslandSize, MarkPiece, Stroke, handwriting, island_outline, mark_piece};
pub use studio::{Recorder, Studio, StudioAction, recorder_to_stop};
pub use theme::Theme;
pub use timer::TimerState;
pub use tools::{Appearance, SearchPlace, SystemTool};
pub use weather::{Forecast, Sky, Town, WeatherReport, WeatherSpan, WeatherStep};
