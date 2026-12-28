//! What stays above the page: the call, what is on air, the chat, downloads and the shelf of files.
use super::{App, fill, list, when};
use crate::{ports::Download, ui::{AirRow, ChatLine, DownloadRow, Glyph, ShelfTile, StripState}};
use kaleido_application::{LinkState, Shelf};
use kaleido_domain::{CallAction, StudioAction, overall_progress};
use slint::{Color, ComponentHandle, StyledText};
use std::{path::{Path, PathBuf}, rc::Rc};

const MOST_DOWNLOADS: usize = 3;

/// Files and downloads.
#[derive(Default)]
pub struct Part {
    shelf: Shelf,
    downloads: Vec<Download>,
    is_reading: bool,
    last_copied: Option<String>,
    skips_copied: bool,
    shown_messages: Vec<String>,
}

impl Part {
    /// How far all downloads are, together.
    pub fn progress(&self) -> String {
        let fractions: Vec<_> = self.downloads.iter().map(|download| download.fraction).collect();
        overall_progress(&fractions).map(percent).unwrap_or_default()
    }

    /// What is copied now was there before the user said yes.
    pub fn skip_copied(&mut self) {
        self.skips_copied = true;
    }
}

impl App {
    pub(super) fn connect_strips(self: &Rc<Self>) {
        let state = self.window.global::<StripState>();
        when!(self, state.on_called, |app, button| {
            let call = app.connections.borrow().call().cloned().unwrap_or_default();
            let action = match button {
                0 if call.is_muted => CallAction::Unmute,
                0 => CallAction::Mute,
                1 if call.is_deafened => CallAction::Undeafen,
                1 => CallAction::Deafen,
                _ => CallAction::Leave,
            };
            app.act_on_call(action, |app, problem| { app.connections.borrow_mut().call_refusal = problem; app.refresh() })
        });
        when!(self, state.on_stopped, |app, id| {
            let action = if id == 0 { StudioAction::StopRecording } else { StudioAction::StopStream };
            app.act_on_studio(action, |app, problem| { app.connections.borrow_mut().obs_refusal = problem; app.refresh() })
        });
        when!(self, state.on_chat_hidden, |app| { let _ = app.show_chat(false); });
        when!(self, state.on_chat_retried, |app| { let _ = app.show_chat(true); });
        when!(self, state.on_shelf_opened, |app, path| app.open(&path));
        when!(self, state.on_shelf_cleared, |app| { app.strips.borrow_mut().shelf.keep(&[]); app.refresh() });
    }

    /// A file is over the island, or left.
    pub(super) fn reach(self: &Rc<Self>, is_near: bool) {
        self.window.global::<StripState>().set_is_targeted(is_near);
        self.island.borrow_mut().reach(is_near);
        if is_near {
            self.expand(false);
        }
        self.animate();
    }

    /// Keeps a file that was dropped. Only its place is remembered.
    pub fn catch(self: &Rc<Self>, file: PathBuf) {
        self.reach(false);
        self.window.set_catches(self.window.get_catches() + 1);
        self.shelve(vec![file.display().to_string()]);
    }

    /// Puts files on the shelf.
    pub fn shelve(self: &Rc<Self>, files: Vec<String>) {
        self.strips.borrow_mut().shelf.add(files);
        self.refresh();
    }

    pub(super) fn tick_strips(self: &Rc<Self>) {
        if !self.strips.borrow().shelf.files().is_empty() && !self.system.pretends {
            let present: Vec<_> = self.strips.borrow().shelf.files().iter().filter(|file| Path::new(file).exists()).cloned().collect();
            self.strips.borrow_mut().shelf.keep(&present);
        }
        self.read_downloads();
        self.read_copied();
    }

    fn read_downloads(self: &Rc<Self>) {
        if !self.engine.borrow().settings().shows_downloads {
            return self.follow_downloads(Vec::new());
        }
        if std::mem::replace(&mut self.strips.borrow_mut().is_reading, true) {
            return;
        }
        let downloads = self.system.downloads.clone();
        self.aside(move || downloads.read(), |app, now| {
            app.strips.borrow_mut().is_reading = false;
            app.follow_downloads(now);
        });
    }

    /// Shows what downloads now.
    pub fn follow_downloads(&self, now: Vec<Download>) {
        self.engine.borrow_mut().set_downloading(!now.is_empty());
        self.strips.borrow_mut().downloads = now;
        self.show_strips();
    }

    /// Remembers a new copied text, only when the user said yes and private texts can be told apart.
    fn read_copied(self: &Rc<Self>) {
        let clipboard = self.system.clipboard.clone();
        if self.system.pretends || !self.engine.borrow().settings().keeps_clips || !clipboard.knows_secrets() {
            return;
        }
        self.aside(move || clipboard.read(), |app, copied| {
            let mut part = app.strips.borrow_mut();
            let text = copied.as_ref().map(|copied| copied.text.clone());
            let is_new = text != part.last_copied;
            part.last_copied = text;
            let is_skipped = std::mem::take(&mut part.skips_copied);
            drop(part);
            if let (true, false, Some(copied)) = (is_new, is_skipped, copied) {
                app.engine.borrow_mut().record_clip(copied.text, copied.is_secret);
                app.refresh();
            }
        });
    }

    pub(super) fn show_strips(&self) {
        let (state, words, connections) = (self.window.global::<StripState>(), self.words(), self.connections.borrow());
        state.set_in_call(connections.call().is_some());
        if let Some(call) = connections.call() {
            state.set_channel(if call.channel.is_empty() { words.say("In a call") } else { call.channel.clone() }.into());
            state.set_is_muted(call.is_muted);
            state.set_is_deafened(call.is_deafened);
            state.set_call_problem(connections.call_refusal.is_some());
            state.set_call_note(match &connections.call_refusal {
                Some(problem) => problem.clone(),
                None if call.is_deafened => words.say("You hear nobody"),
                None if call.is_muted => words.say("Nobody hears you"),
                None => "Discord".into(),
            }.into());
        }
        let studio = connections.studio();
        let row = |id, glyph, title: &str| AirRow { id, glyph, title: words.say(title).into(), note: connections.obs_refusal.clone().unwrap_or_else(|| "OBS".into()).into(), is_problem: connections.obs_refusal.is_some() };
        let recording = studio.is_recording.then(|| row(0, Glyph::Record, "OBS is recording"));
        let live = studio.is_live.then(|| row(1, Glyph::Broadcast, "You are live"));
        fill!(state, get_on_air, set_on_air, recording.into_iter().chain(live).collect());

        let engine = self.engine.borrow();
        state.set_shows_chat(engine.is_chat_open());
        state.set_chat_channel(engine.settings().chat_channel.as_str().into());
        let link = connections.twitch.state();
        state.set_chat_failed(link == LinkState::Failed);
        state.set_chat_note(match link {
            LinkState::Failed => connections.twitch.problem(),
            _ if !connections.messages().is_empty() => String::new(),
            LinkState::On => words.say("Nobody has written yet."),
            LinkState::Off | LinkState::Connecting => "…".into(),
        }.into());
        let mut part = self.strips.borrow_mut();
        let messages: Vec<_> = connections.messages().iter().map(|message| message.id.clone()).collect();
        if messages != part.shown_messages {
            state.set_chat(list(connections.messages().iter().map(|message| ChatLine {
                author: message.author.as_str().into(),
                ink: Color::from_argb_encoded(0xFF00_0000 | message.color),
                text: said(&message.author, message.color, &message.text),
            })));
            part.shown_messages = messages;
        }

        fill!(state, get_downloads, set_downloads, part.downloads.iter().take(MOST_DOWNLOADS).enumerate().map(|(index, download)| DownloadRow {
            id: index as i32,
            name: download.name.as_str().into(),
            note: download.fraction.map_or_else(|| download.size.clone(), percent).into(),
            fraction: download.fraction.unwrap_or(0.0) as f32,
            is_known: download.fraction.is_some(),
        }).collect());
        fill!(state, get_shelf, set_shelf, part.shelf.files().iter().map(|file| ShelfTile { path: file.as_str().into(), name: Path::new(file).file_name().unwrap_or_default().to_string_lossy().as_ref().into() }).collect());
    }
}

fn percent(fraction: f64) -> String {
    format!("{:.0}%", fraction * 100.0)
}

/// A line of the chat. What a stranger wrote is never read as markup.
fn said(author: &str, color: u32, text: &str) -> StyledText {
    let plain = |text: &str| text.chars().flat_map(|letter| letter.is_ascii_punctuation().then_some('\\').into_iter().chain([if letter.is_control() { ' ' } else { letter }])).collect::<String>();
    let markdown = format!("<font color=\"#{color:06X}\">**{}**</font>  {}", plain(author), plain(text));
    StyledText::from_markdown(&markdown).unwrap_or_else(|_| StyledText::from_plain_text(&format!("{author}  {text}")))
}
