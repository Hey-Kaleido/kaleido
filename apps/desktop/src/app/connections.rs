//! Discord, OBS and Twitch, each on its own link that never blocks the island.
use super::{App, News};
use jiff::Timestamp;
use kaleido_application::{CallError, CallLink, CallObserver, ChatError, ChatObserver, Link, LinkState, StudioError, StudioLink, StudioObserver};
use kaleido_chat::TwitchChat;
use kaleido_discord::DiscordLink;
use kaleido_domain::{Call, CallAction, ChatMessage, Studio, StudioAction, chat_channel};
use kaleido_studio::ObsLink;
use std::{rc::Rc, sync::Arc};
use tokio::sync::mpsc::UnboundedSender;

const DISCORD: &str = "discord.com";
const OBS: &str = "obs.localhost";
const PAUSE: u32 = 20;
const CHAT_PAUSE: u32 = 15;

/// One service: how its link is and what went wrong.
pub struct Service<T> {
    link: Link,
    made: Option<Arc<T>>,
    problem: Option<String>,
}

impl<T> Service<T> {
    fn new(pause: u32) -> Self {
        Self { link: Link::new(pause), made: None, problem: None }
    }

    /// How the link is now.
    pub fn state(&self) -> LinkState {
        self.link.state()
    }

    /// Why it failed.
    pub fn problem(&self) -> String {
        if self.state() == LinkState::Failed { self.problem.clone().unwrap_or_default() } else { String::new() }
    }

    fn begin(&mut self) -> Option<u64> {
        self.link.begin(Timestamp::now())
    }

    fn opened(&mut self, attempt: u64, made: T) {
        if self.link.opened(attempt) {
            self.made = Some(Arc::new(made));
        }
    }

    fn failed(&mut self, attempt: u64, problem: Option<String>) {
        if self.link.failed(attempt, problem.is_none()) {
            self.problem = problem;
        }
    }

    /// Whether the link that closed was the current one.
    fn closed(&mut self, attempt: u64) -> bool {
        let is_current = self.link.closed(attempt, Timestamp::now());
        if is_current {
            self.made = None;
        }
        is_current
    }

    fn leave(&mut self) {
        self.link.leave();
        self.made = None;
    }
}

/// Everything connected.
pub struct Part {
    /// Calls.
    pub discord: Service<DiscordLink>,
    /// Recordings and streams.
    pub obs: Service<ObsLink>,
    /// The chat of the stream.
    pub twitch: Service<TwitchChat>,
    /// Whether Discord gave its permission.
    pub is_allowed: bool,
    /// Whether OBS refused the last order, in words.
    pub obs_refusal: Option<String>,
    /// Whether Discord refused the last order, in words.
    pub call_refusal: Option<String>,
    knows_permit: bool,
    call: Option<Call>,
    studio: Studio,
    messages: Vec<ChatMessage>,
}

impl Default for Part {
    fn default() -> Self {
        Self {
            discord: Service::new(PAUSE),
            obs: Service::new(PAUSE),
            twitch: Service::new(CHAT_PAUSE),
            is_allowed: false,
            obs_refusal: None,
            call_refusal: None,
            knows_permit: false,
            call: None,
            studio: Studio::default(),
            messages: Vec::new(),
        }
    }
}

impl Part {
    /// The call the user is in.
    pub fn call(&self) -> Option<&Call> {
        self.call.as_ref()
    }

    /// What OBS does.
    pub fn studio(&self) -> Studio {
        self.studio
    }

    /// What the chat keeps.
    pub fn messages(&self) -> &[ChatMessage] {
        &self.messages
    }
}

/// Sends what a link says to the thread of the interface.
struct Relay(UnboundedSender<News>, u64);

impl CallObserver for Relay {
    fn call_changed(&self, call: Option<Call>) {
        let _ = self.0.send(News::Call(self.1, call));
    }
    fn permit_changed(&self, permit: String) {
        let _ = self.0.send(News::Permit(self.1, permit));
    }
    fn call_link_closed(&self) {
        let _ = self.0.send(News::CallClosed(self.1));
    }
}

impl StudioObserver for Relay {
    fn studio_changed(&self, studio: Studio) {
        let _ = self.0.send(News::Studio(self.1, studio));
    }
    fn studio_link_closed(&self) {
        let _ = self.0.send(News::StudioClosed(self.1));
    }
}

impl ChatObserver for Relay {
    fn chat_changed(&self, messages: Vec<ChatMessage>) {
        let _ = self.0.send(News::Chat(self.1, messages));
    }
    fn chat_link_closed(&self) {
        let _ = self.0.send(News::ChatClosed(self.1));
    }
}

impl App {
    pub(super) fn tick_connections(self: &Rc<Self>) {
        if self.system.pretends {
            return;
        }
        let now = Timestamp::now();
        let settings = self.engine.borrow().settings().clone();
        if !std::mem::replace(&mut self.connections.borrow_mut().knows_permit, true) {
            let secrets = self.system.secrets.clone();
            self.aside(move || secrets.read(DISCORD).is_some(), |app, is_allowed| app.connections.borrow_mut().is_allowed = is_allowed);
        }
        if self.connections.borrow().is_allowed && !settings.discord_app_id.is_empty() && self.connections.borrow().discord.link.is_due(now) {
            self.connect_discord(false);
        }
        if settings.follows_studio && self.connections.borrow().obs.link.is_due(now) {
            self.connect_obs(false);
        }
        self.engine.borrow_mut().follow_stream(self.connections.borrow().studio.is_live);
        self.connect_chat();
        self.mark_on_air();
    }

    fn mark_on_air(&self) {
        let studio = self.connections.borrow().studio;
        self.engine.borrow_mut().set_on_air(studio.is_recording || studio.is_live);
    }

    /// Takes what a link said, unless a newer attempt replaced it.
    pub(super) fn hear(self: &Rc<Self>, news: News) {
        let mut part = self.connections.borrow_mut();
        match news {
            News::Call(attempt, call) if part.discord.link.takes(attempt) => { drop(part); self.join_call(call) }
            News::Permit(attempt, permit) if part.discord.link.takes(attempt) => {
                let secrets = self.system.secrets.clone();
                drop(part);
                self.aside(move || secrets.save(DISCORD, &permit), |app, result| { app.connections.borrow_mut().is_allowed = result.is_ok(); app.refresh() });
            }
            News::CallClosed(attempt) if part.discord.closed(attempt) => { drop(part); self.join_call(None) }
            News::Studio(attempt, studio) if part.obs.link.takes(attempt) => part.studio = studio,
            News::StudioClosed(attempt) if part.obs.closed(attempt) => part.studio = Studio::default(),
            News::Chat(attempt, messages) if part.twitch.link.takes(attempt) => part.messages = messages,
            News::ChatClosed(attempt) => { part.twitch.closed(attempt); }
            _ => {}
        }
        self.mark_on_air();
    }

    /// Shows a call, or that it ended.
    pub fn join_call(&self, call: Option<Call>) {
        self.engine.borrow_mut().record_call(call.clone());
        self.connections.borrow_mut().call = call;
    }

    /// Shows what OBS does.
    pub fn watch_studio(self: &Rc<Self>, studio: Studio) {
        self.engine.borrow_mut().follow_stream(studio.is_live);
        self.connections.borrow_mut().studio = studio;
        self.mark_on_air();
        self.refresh();
    }

    /// Shows a chat for pictures.
    pub fn pretend_chat(&self, messages: Vec<ChatMessage>) {
        self.connections.borrow_mut().messages = messages;
    }

    /// Asks Discord for its permission, or uses the one it gave.
    pub(super) fn connect_discord(self: &Rc<Self>, is_asking: bool) {
        let Some(attempt) = self.connections.borrow_mut().discord.begin() else { return };
        let (app_id, secrets) = (self.engine.borrow().settings().discord_app_id.clone(), self.system.secrets.clone());
        let relay = Arc::new(Relay(self.news.clone(), attempt));
        let work = async move {
            let permit = tokio::task::spawn_blocking(move || secrets.read(DISCORD)).await.ok().flatten();
            if !is_asking && permit.is_none() {
                return Err(CallError::NotAllowed);
            }
            DiscordLink::connect(&app_id, permit, relay).await
        };
        self.later(work, move |app, made| {
            match made {
                Ok(made) => app.connections.borrow_mut().discord.opened(attempt, made),
                Err(error) => {
                    if !app.connections.borrow().discord.link.takes(attempt) {
                        return;
                    }
                    if error == CallError::NotAllowed {
                        app.forget_permit();
                    }
                    // A closed Discord is normal; anything else needs the user.
                    let problem = (is_asking || !error.is_passing()).then(|| app.explain_call(&error));
                    app.connections.borrow_mut().discord.failed(attempt, problem);
                }
            }
            app.refresh();
        });
        self.refresh();
    }

    fn forget_permit(self: &Rc<Self>) {
        self.connections.borrow_mut().is_allowed = false;
        let secrets = self.system.secrets.clone();
        self.aside(move || secrets.erase(DISCORD), |_, _| {});
    }

    pub(super) fn leave_discord(self: &Rc<Self>) {
        self.connections.borrow_mut().discord.leave();
        self.forget_permit();
        self.join_call(None);
        self.refresh();
    }

    pub(super) fn act_on_call(self: &Rc<Self>, action: CallAction, then: fn(&Rc<Self>, Option<String>)) {
        let words = self.words();
        let Some(discord) = self.connections.borrow().discord.made.clone() else {
            return then(self, Some(words.say("Discord is not connected. Set it up in Settings, Connections.")));
        };
        if self.connections.borrow().call.is_none() && action == CallAction::Leave {
            return then(self, Some(words.say("You are not in a call.")));
        }
        self.later(async move { discord.act(action).await }, move |app, result| {
            then(app, result.err().map(|error| app.explain_call(&error)));
            app.refresh();
        });
    }

    fn explain_call(&self, error: &CallError) -> String {
        let words = self.words();
        words.say(match error {
            CallError::NotRunning => "Open Discord first.",
            CallError::NotAllowed => "Discord did not allow the connection.",
            CallError::UnknownApp => "Discord does not know that application ID.",
            CallError::Unreachable => "Discord did not answer in time.",
            CallError::Failed(detail) => return words.fill("Discord answered: %@", &[detail]),
        })
    }

    /// Saves the password of OBS and connects.
    pub(super) fn follow_obs(self: &Rc<Self>, port: Option<u16>, password: String) {
        let secrets = self.system.secrets.clone();
        let has_saved = self.engine.borrow().settings().follows_studio;
        self.aside(move || if !password.is_empty() { secrets.save(OBS, &password) } else if has_saved { Ok(()) } else { secrets.erase(OBS) }, move |app, result| {
            if let Err(refusal) = result {
                let problem = app.explain(&refusal);
                let mut part = app.connections.borrow_mut();
                part.obs.link.refuse();
                part.obs.problem = Some(problem);
                drop(part);
                return app.refresh();
            }
            app.prefer(|settings| { settings.follows_studio = true; settings.studio_port = port.unwrap_or(settings.studio_port) });
            app.connect_obs(true);
        });
    }

    fn connect_obs(self: &Rc<Self>, is_asking: bool) {
        let Some(attempt) = self.connections.borrow_mut().obs.begin() else { return };
        let (port, secrets) = (self.engine.borrow().settings().studio_port, self.system.secrets.clone());
        let relay = Arc::new(Relay(self.news.clone(), attempt));
        let work = async move {
            let password = tokio::task::spawn_blocking(move || secrets.read(OBS)).await.ok().flatten();
            ObsLink::connect(port, password.as_deref(), relay).await
        };
        self.later(work, move |app, made| {
            match made {
                Ok(made) => app.connections.borrow_mut().obs.opened(attempt, made),
                Err(error) => {
                    let problem = (is_asking || error != StudioError::NotRunning).then(|| app.explain_studio(&error));
                    app.connections.borrow_mut().obs.failed(attempt, problem);
                }
            }
            app.refresh();
        });
        self.refresh();
    }

    pub(super) fn leave_obs(self: &Rc<Self>) {
        {
            let mut part = self.connections.borrow_mut();
            part.obs.leave();
            part.studio = Studio::default();
        }
        self.prefer(|settings| settings.follows_studio = false);
        let secrets = self.system.secrets.clone();
        self.aside(move || secrets.erase(OBS), |_, _| {});
        self.mark_on_air();
        self.refresh();
    }

    pub(super) fn act_on_studio(self: &Rc<Self>, action: StudioAction, then: fn(&Rc<Self>, Option<String>)) {
        let Some(obs) = self.connections.borrow().obs.made.clone() else {
            return then(self, Some(self.words().say("OBS is not connected. Set it up in Settings, Connections.")));
        };
        self.later(async move { obs.act(action).await }, move |app, result| {
            then(app, result.err().map(|error| app.explain_studio(&error)));
            app.refresh();
        });
    }

    fn explain_studio(&self, error: &StudioError) -> String {
        let words = self.words();
        words.say(match error {
            StudioError::NotRunning => "Open OBS and turn on its WebSocket server.",
            StudioError::WrongPassword => "OBS did not accept that password.",
            StudioError::Unreachable => "OBS did not answer in time.",
            StudioError::Failed(detail) => return words.fill("OBS answered: %@", &[detail]),
        })
    }

    /// Follows another channel; empty for none. False when it is not a channel.
    pub(super) fn use_channel(self: &Rc<Self>, text: &str) -> bool {
        let name = if text.trim().is_empty() { Some(String::new()) } else { chat_channel(text) };
        let Some(name) = name else { return false };
        if name != self.engine.borrow().settings().chat_channel {
            self.prefer(|settings| settings.chat_channel = name);
            self.leave_chat();
            self.connect_chat();
            if self.engine.borrow().is_chat_open() { self.expand(false); }
        }
        self.refresh();
        true
    }

    /// Opens or closes the chat, and says why it cannot.
    pub fn show_chat(self: &Rc<Self>, on: bool) -> Option<String> {
        let is_done = self.engine.borrow_mut().show_chat(on);
        if on {
            self.connections.borrow_mut().twitch.link.retry();
        }
        self.connect_chat();
        if on && is_done { self.expand(false); }
        self.refresh();
        (!is_done).then(|| self.words().say("Write your Twitch channel in Settings, Connections."))
    }

    fn leave_chat(&self) {
        let mut part = self.connections.borrow_mut();
        part.twitch.leave();
        part.messages.clear();
    }

    fn connect_chat(self: &Rc<Self>) {
        if self.system.pretends {
            return;
        }
        if !self.engine.borrow().is_chat_open() {
            if self.connections.borrow().twitch.state() != LinkState::Off {
                self.leave_chat();
            }
            return;
        }
        if !self.connections.borrow().twitch.link.is_due(Timestamp::now()) {
            return;
        }
        let Some(attempt) = self.connections.borrow_mut().twitch.begin() else { return };
        let channel = self.engine.borrow().settings().chat_channel.clone();
        let (relay, name) = (Arc::new(Relay(self.news.clone(), attempt)), channel.clone());
        self.later(async move { TwitchChat::connect(&name, relay).await }, move |app, made| {
            match made {
                Ok(made) => app.connections.borrow_mut().twitch.opened(attempt, made),
                Err(error) => {
                    let words = app.words();
                    let problem = if error == ChatError::NoChannel { words.fill("Twitch has no channel named %@.", &[&channel]) } else { words.say("Twitch did not answer.") };
                    app.connections.borrow_mut().twitch.failed(attempt, Some(problem));
                }
            }
            app.refresh();
        });
    }
}
