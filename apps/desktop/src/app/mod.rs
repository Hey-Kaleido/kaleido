//! Connects the core, the interface and the system.
mod agents;
mod assistant;
mod brain;
mod computer;
mod connections;
mod day;
mod music;
mod notices;
mod settings;
mod strips;
mod voice;
mod weather;
mod welcome;
mod window;

use crate::{calendar::Calendar, features::Island, platform::{Host, Store, prefers_no_motion}, ports::Adapters, ui::{AppWindow, SettingsWindow, WelcomeWindow}, words::Words};
use kaleido_application::{AssistantEvent, Engine};
use kaleido_domain::{Call, ChatMessage, Page, PieceKind, Studio};
use serde::{Deserialize, Serialize};
use slint::{ComponentHandle, Model, ModelRc, Timer, TimerMode, VecModel};
use std::{cell::{Cell, RefCell}, error::Error, future::Future, rc::Rc, time::{Duration, Instant}};
use tokio::{runtime::Runtime, sync::mpsc::{UnboundedSender, unbounded_channel}};

/// Connects a callback of the interface with the app, which it never keeps alive.
macro_rules! when {
    ($app:expr, $target:ident.$hook:ident, |$me:ident $(, $argument:pat_param)*| $body:expr) => {{
        let weak = std::rc::Rc::downgrade($app);
        $target.$hook(move |$($argument),*| {
            if let Some($me) = weak.upgrade() {
                $body;
            }
        });
    }};
}
use when;

/// Something that arrived from another thread.
pub enum News {
    /// A coding agent changed.
    Agents,
    /// The call of an attempt to connect.
    Call(u64, Option<Call>),
    /// A new permission to reconnect.
    Permit(u64, String),
    /// The connection with Discord ended.
    CallClosed(u64),
    /// What OBS does.
    Studio(u64, Studio),
    /// The connection with OBS ended.
    StudioClosed(u64),
    /// Everything the chat keeps.
    Chat(u64, Vec<ChatMessage>),
    /// The connection with the chat ended.
    ChatClosed(u64),
}

/// Choices that only this app has.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Choices {
    /// Whether the welcome ended.
    pub is_welcomed: bool,
    /// Language of the interface; none follows the system.
    pub language: Option<String>,
}

/// The whole app.
pub struct App {
    window: AppWindow,
    settings: RefCell<Option<SettingsWindow>>,
    welcome: RefCell<Option<WelcomeWindow>>,
    words: RefCell<Rc<Words>>,
    calendar: RefCell<Rc<Calendar>>,
    locale: String,
    system: Adapters,
    store: Store,
    choices: RefCell<Choices>,
    runtime: Runtime,
    news: UnboundedSender<News>,
    engine: RefCell<Engine<Host>>,
    island: RefCell<Island>,
    page: Cell<Page>,
    is_passive: Cell<bool>,
    is_pinned: Cell<bool>,
    retires_at: Cell<Option<Instant>>,
    frames: Timer,
    last_frame: Cell<Instant>,
    open_height: Cell<f64>,
    assistant: assistant::Part,
    brain: RefCell<brain::Part>,
    agents: RefCell<agents::Part>,
    music: RefCell<music::Part>,
    computer: RefCell<computer::Part>,
    connections: RefCell<connections::Part>,
    weather: RefCell<weather::Part>,
    strips: RefCell<strips::Part>,
    voice: RefCell<voice::Part>,
    front: Cell<Option<u64>>,
    is_covered: Cell<bool>,
    updates: RefCell<settings::Updates>,
    greeting: RefCell<welcome::Part>,
}

/// Runs until the user quits.
pub fn run() -> Result<(), Box<dyn Error>> {
    let store = Store::of_user();
    let app = App::new(store, crate::platform::adapters(), &sys_locale::get_locale().unwrap_or_default(), !prefers_no_motion())?;
    let _tray = app.show_tray()?;
    app.start_agents();
    app.window.show()?;
    app.place(false);
    if !app.choices.borrow().is_welcomed {
        app.show_welcome();
    }
    let clock = Timer::default();
    let weak = Rc::downgrade(&app);
    clock.start(TimerMode::Repeated, Duration::from_secs(1), move || { if let Some(app) = weak.upgrade() { app.tick() } });
    #[cfg(any(windows, target_os = "linux"))]
    let _shortcuts = app.listen_to_shortcuts();
    slint::run_event_loop_until_quit()?;
    Ok(())
}

impl App {
    /// Builds the window without showing it.
    pub fn new(store: Store, system: Adapters, locale: &str, has_motion: bool) -> Result<Rc<Self>, Box<dyn Error>> {
        let choices: Choices = store.read("desktop.json").unwrap_or_default();
        let language = choices.language.clone().unwrap_or_else(|| locale.to_owned());
        let window = AppWindow::new()?;
        let (news, mut arrivals) = unbounded_channel();
        let app = Rc::new(Self {
            settings: RefCell::default(),
            welcome: RefCell::default(),
            words: RefCell::new(Rc::new(Words::new(&language))),
            calendar: RefCell::new(Rc::new(Calendar::new(&language))),
            locale: locale.to_owned(),
            engine: RefCell::new(Engine::new(Host::new(store.clone(), &system))),
            choices: RefCell::new(choices),
            runtime: tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build()?,
            news,
            island: RefCell::new(Island::new(has_motion)),
            page: Cell::new(Page::Assistant),
            is_passive: Cell::default(),
            is_pinned: Cell::default(),
            retires_at: Cell::default(),
            frames: Timer::default(),
            last_frame: Cell::new(Instant::now()),
            open_height: Cell::default(),
            assistant: assistant::Part::default(),
            brain: RefCell::default(),
            agents: RefCell::default(),
            music: RefCell::default(),
            computer: RefCell::default(),
            connections: RefCell::default(),
            weather: RefCell::default(),
            strips: RefCell::default(),
            voice: RefCell::default(),
            front: Cell::default(),
            is_covered: Cell::default(),
            updates: RefCell::default(),
            greeting: RefCell::default(),
            store,
            system,
            window,
        });
        app.speak_language();
        app.connect_window(has_motion);
        app.connect_assistant();
        app.connect_day();
        app.connect_music();
        app.connect_computer();
        app.connect_agents();
        app.connect_notices();
        app.connect_strips();
        app.look_for_key();
        app.find_voices();
        let weak = Rc::downgrade(&app);
        slint::spawn_local(async move {
            while let Some(news) = arrivals.recv().await {
                let Some(app) = weak.upgrade() else { break };
                app.receive(news);
            }
        })?;
        app.refresh();
        app.draw();
        Ok(app)
    }

    /// The window, for pictures.
    pub fn window(&self) -> &AppWindow {
        &self.window
    }

    /// Texts in the language of the user.
    pub fn words(&self) -> Rc<Words> {
        self.words.borrow().clone()
    }

    /// Dates in the language of the user.
    pub fn calendar(&self) -> Rc<Calendar> {
        self.calendar.borrow().clone()
    }

    /// The rules, for pictures.
    pub fn engine(&self) -> &RefCell<Engine<Host>> {
        &self.engine
    }

    /// Runs something slow elsewhere and comes back with its result.
    fn later<T: Send + 'static>(self: &Rc<Self>, work: impl Future<Output = T> + Send + 'static, then: impl FnOnce(&Rc<Self>, T) + 'static) {
        self.follow(self.runtime.spawn(work), then);
    }

    /// Runs something that blocks elsewhere and comes back with its result.
    fn aside<T: Send + 'static>(self: &Rc<Self>, work: impl FnOnce() -> T + Send + 'static, then: impl FnOnce(&Rc<Self>, T) + 'static) {
        self.follow(self.runtime.spawn_blocking(work), then);
    }

    fn follow<T: 'static>(self: &Rc<Self>, work: tokio::task::JoinHandle<T>, then: impl FnOnce(&Rc<Self>, T) + 'static) {
        let weak = Rc::downgrade(self);
        let spawned = slint::spawn_local(async move {
            if let (Ok(result), Some(app)) = (work.await, weak.upgrade()) {
                then(&app, result);
            }
        });
        if let Err(error) = spawned {
            eprintln!("Kaleido could not wait for something: {error}");
        }
    }

    fn receive(self: &Rc<Self>, news: News) {
        match news {
            News::Agents => self.follow_agents(),
            news => self.hear(news),
        }
        self.refresh();
    }

    /// About once per second.
    pub fn tick(self: &Rc<Self>) {
        self.follow_agents();
        if self.engine.borrow().assistant().feedback.is_some() {
            self.tell(AssistantEvent::Ticked);
        }
        self.engine.borrow_mut().tick();
        let has_finished = self.engine.borrow_mut().take_finished_timer();
        if has_finished {
            self.announce();
        }
        self.tick_connections();
        self.tick_music();
        self.tick_computer();
        self.tick_strips();
        self.tick_weather();
        self.tick_updates();
        self.greet();
        self.retire_when_ignored();
        self.step_aside();
        self.refresh();
    }

    /// Reads the core again and shows it.
    pub fn refresh(self: &Rc<Self>) {
        self.show_assistant();
        self.show_day();
        self.show_music();
        self.show_computer();
        self.show_agents();
        self.show_notices();
        self.show_strips();
        self.show_island();
        self.show_settings_state();
        self.animate();
    }

    fn save_choices(&self) {
        self.store.write("desktop.json", &*self.choices.borrow());
    }

    /// Changes the shared preferences and applies them.
    pub fn prefer(&self, change: impl FnOnce(&mut kaleido_domain::Settings)) {
        let mut engine = self.engine.borrow_mut();
        let mut settings = engine.settings().clone();
        change(&mut settings);
        if settings != *engine.settings() {
            engine.update_settings(settings);
        }
    }

    /// Something of the user's got done.
    pub fn record(&self, kind: PieceKind) {
        self.engine.borrow_mut().record_piece(kind);
    }
}

/// Updates a list in place, so the rows that stay are not built again. Gives back a new list when there was none.
fn sync<T: Clone + PartialEq + 'static>(shown: &ModelRc<T>, rows: Vec<T>) -> Option<ModelRc<T>> {
    let Some(model) = shown.as_any().downcast_ref::<VecModel<T>>() else {
        return (!rows.is_empty()).then(|| ModelRc::new(VecModel::from(rows)));
    };
    while model.row_count() > rows.len() {
        model.remove(model.row_count() - 1);
    }
    for (index, row) in rows.into_iter().enumerate() {
        match model.row_data(index) {
            Some(before) if before == row => {}
            Some(_) => model.set_row_data(index, row),
            None => model.push(row),
        }
    }
    None
}

/// Shows rows in a list of the interface.
macro_rules! fill {
    ($state:expr, $get:ident, $set:ident, $rows:expr) => {
        if let Some(model) = $crate::app::sync(&$state.$get(), $rows) {
            $state.$set(model);
        }
    };
}
use fill;

fn list<T: Clone + 'static>(rows: impl IntoIterator<Item = T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from_iter(rows))
}
