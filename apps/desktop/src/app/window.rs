//! The island on the screen: where it is, how it opens and what it says closed.
use super::{App, fill, list, when};
use crate::{features::{CLOSED_HEIGHT, PEEK_ROOM, commands, height_around}, motion::{ISLAND_WIDTH, SHOULDER}, palette, ui::{AppWindow, AssistantState, Glyph, MarkMood, Motion, MusicState, PageKind, Segment, Shapes, Status, Tray}};
use jiff::Timestamp;
use kaleido_application::AssistantEvent;
use kaleido_domain::{MarkPiece, Module, Mood, MoodSigns, NoticeKind, Page, PillFocus, Theme, TimerState, mark_piece, mood, page_to_open, pages};
use slint::{ComponentHandle, Global, LogicalSize, PhysicalPosition, TimerMode, winit_030::{EventResult, WinitWindowAccessor, winit::event::WindowEvent}};
use std::{error::Error, rc::Rc, time::{Duration, Instant}};

const FRAME: Duration = Duration::from_millis(8);
/// Room around the open island for the bar, the drop and the shadow.
const OPEN_ROOM: (f64, f64) = (72.0, 110.0);
const TALLEST: f64 = 700.0;
/// An island that opened by itself steps aside after a while.
const PATIENCE: Duration = Duration::from_secs(12);
const SEGMENT: f64 = 83.0;
const LONGEST_TITLE: usize = 30;

impl App {
    pub(super) fn connect_window(self: &Rc<Self>, has_motion: bool) {
        let window = &self.window;
        draw_shapes(window, has_motion);
        when!(self, window.on_opened, |app| if app.is_open() && !app.is_passive.get() { app.collapse() } else { app.open_focus() });
        when!(self, window.on_escaped, |app| app.escape());
        when!(self, window.on_left, |app| app.collapse());
        when!(self, window.on_frame, |app| app.next_frame());
        when!(self, window.on_tab_chosen, |app, index| { let page = app.pages().get(index as usize).copied(); page.map(|page| app.show_page(page)) });
        when!(self, window.on_settings_opened, |app| app.show_settings(None));
        when!(self, window.on_hovered, |app| app.hover());
        let weak = Rc::downgrade(self);
        window.window().on_winit_window_event(move |_, event| {
            if let Some(app) = weak.upgrade() {
                match event {
                    WindowEvent::Focused(true) => app.is_passive.set(false),
                    WindowEvent::Focused(false) if !app.is_passive.get() => app.collapse(),
                    WindowEvent::HoveredFile(_) => app.reach(true),
                    WindowEvent::HoveredFileCancelled => app.reach(false),
                    WindowEvent::DroppedFile(path) => app.catch(path.clone()),
                    _ => {}
                }
            }
            EventResult::Propagate
        });
    }

    /// The icon near the clock. The app works without it.
    pub(super) fn show_tray(self: &Rc<Self>) -> Result<Tray, Box<dyn Error>> {
        let tray = Tray::new()?;
        when!(self, tray.on_opened, |app| app.expand(true));
        when!(self, tray.on_settings, |app| app.show_settings(None));
        tray.on_quit(|| { let _ = slint::quit_event_loop(); });
        tray.show()?;
        Ok(tray)
    }

    pub(super) fn is_open(&self) -> bool {
        self.island.borrow().is_open()
    }

    /// Opens the page about what the closed island shows.
    fn open_focus(self: &Rc<Self>) {
        if !self.is_open() && let Some(page) = self.engine.borrow().focus().page() {
            self.page.set(page);
        }
        self.expand(true);
    }

    /// Opens the island. Without focus it never captures what the user is typing elsewhere.
    pub fn expand(self: &Rc<Self>, takes_focus: bool) {
        if !self.is_present() {
            return;
        }
        if !self.is_open() {
            self.prepare_to_open();
            self.front.set(self.system.machine.front());
            self.is_passive.set(!takes_focus);
            self.retires_at.set((!takes_focus).then(|| Instant::now() + PATIENCE));
            self.island.borrow_mut().set_open(true);
            self.window.set_is_open(true);
            self.open_height.set(self.wanted_height());
            self.place(true);
        }
        if takes_focus {
            self.is_passive.set(false);
            self.window.window().with_winit_window(|window| window.focus_window());
            self.focus_field();
        }
        self.refresh();
    }

    /// Closes the island. Unfinished requests are kept.
    pub fn collapse(self: &Rc<Self>) {
        if !self.is_open() || self.is_pinned.get() {
            return;
        }
        // Before it closes, so the closed island never shows what was just seen.
        self.engine.borrow_mut().mark_notices_seen();
        let had_keyboard = !self.is_passive.replace(false);
        if let Some(window) = self.front.take().filter(|_| had_keyboard) {
            self.system.machine.bring_front(window);
        }
        self.retires_at.set(None);
        self.island.borrow_mut().set_open(false);
        self.window.set_is_open(false);
        self.refresh();
    }

    /// Keeps the island open, for pictures.
    pub fn pin(&self, is_pinned: bool) {
        self.is_pinned.set(is_pinned);
    }

    /// Opens by itself to show something, without taking the keyboard.
    pub(super) fn ask_attention(self: &Rc<Self>, page: Page) {
        if self.is_present() && !self.is_open() {
            self.page.set(page);
        }
        self.expand(false);
    }

    /// Closes an island that opened by itself and nobody used.
    pub(super) fn relax(self: &Rc<Self>) {
        if self.is_passive.get() {
            self.collapse();
        }
    }

    pub(super) fn retire_when_ignored(self: &Rc<Self>) {
        if self.retires_at.get().is_some_and(|at| at <= Instant::now()) {
            if self.window.get_has_hover() {
                self.retires_at.set(Some(Instant::now() + PATIENCE));
            } else {
                self.retires_at.set(None);
                self.relax();
            }
        }
    }

    /// The closed island hides while a film or a game fills the screen.
    pub(super) fn step_aside(self: &Rc<Self>) {
        let machine = self.system.machine.clone();
        self.aside(move || machine.is_covered(), |app, is_covered| {
            let hides = is_covered && !app.is_open();
            if app.is_covered.replace(hides) != hides {
                app.window.window().with_winit_window(|window| window.set_visible(!hides));
            }
        });
    }

    /// Nobody can see the island before the welcome ends.
    pub(super) fn is_present(&self) -> bool {
        self.system.pretends || self.choices.borrow().is_welcomed
    }

    /// Shows a page of the open island.
    pub fn show_page(self: &Rc<Self>, page: Page) {
        let place = |page: Page| Page::ALL.iter().position(|known| *known == page);
        let before = self.page.replace(page);
        if before != page {
            self.window.set_moves_forward(place(page) >= place(before));
            self.window.global::<crate::ui::NoticeState>().set_is_shown(false);
            if self.is_open() {
                self.island.borrow_mut().pull(9.0, self.lean(page));
            }
        }
        self.refresh();
        if page == Page::Assistant {
            self.focus_field();
        }
    }

    pub(super) fn pages(&self) -> Vec<Page> {
        pages(&self.engine.borrow().settings().modules, self.has_ask())
    }

    /// Puts the keyboard in the text field.
    pub(super) fn focus_field(&self) {
        let state = self.window.global::<AssistantState>();
        state.set_focus_turn(state.get_focus_turn() + 1);
    }

    /// News that arrives while the island is closed stretches it for a moment.
    pub(super) fn announce(&self) {
        if !self.is_open() {
            self.island.borrow_mut().pull(6.0, 0.0);
        }
        if self.engine.borrow().settings().sounds && !self.system.pretends {
            let machine = self.system.machine.clone();
            self.runtime.spawn_blocking(move || machine.chime());
        }
    }

    fn lean(&self, page: Page) -> f64 {
        let pages = self.pages();
        let index = pages.iter().position(|known| *known == page).unwrap_or(0);
        (index as f64 - (pages.len() as f64 - 1.0) / 2.0) * SEGMENT
    }

    fn prepare_to_open(&self) {
        let engine = self.engine.borrow();
        let news = engine.flash().map(|notice| notice.kind);
        self.page.set(page_to_open(self.page.get(), &engine.settings().modules, self.has_ask(), news));
        let has_unseen = engine.notices().iter().any(|notice| !notice.is_seen);
        self.window.global::<crate::ui::NoticeState>().set_is_shown(has_unseen);
    }

    /// The first Escape drops the request, the next one closes.
    fn escape(self: &Rc<Self>) {
        let is_empty = self.engine.borrow().assistant().is_empty();
        if is_empty { self.collapse() } else { self.tell(AssistantEvent::Cancelled) }
    }

    fn hover(self: &Rc<Self>) {
        let is_peeking = self.window.get_has_hover() && !self.is_open();
        self.island.borrow_mut().peek(is_peeking);
        self.animate();
    }

    pub(super) fn mood(&self) -> Mood {
        let engine = self.engine.borrow();
        let view = engine.assistant();
        let feedback = view.feedback.as_ref();
        mood(MoodSigns {
            is_busy: view.is_working || view.is_thinking,
            waits_for_user: self.has_ask() || view.pending.is_some() || feedback.is_some_and(kaleido_application::Outcome::is_problem),
            has_result: feedback.is_some(),
            news: engine.flash().map(|notice| notice.kind),
            is_active: engine.state().is_awake() || self.music.borrow().is_playing() || self.agents.borrow().is_working() || self.is_open(),
        })
    }

    pub(super) fn show_island(&self) {
        let (window, words) = (&self.window, self.words());
        let pages = self.pages();
        let page = self.page.get();
        window.set_page(match page {
            Page::Assistant => PageKind::Ask,
            Page::Day => PageKind::Day,
            Page::Music => PageKind::Music,
            Page::Mac => PageKind::Computer,
            Page::Agents => PageKind::Agents,
        });
        window.set_tab(pages.iter().position(|known| *known == page).unwrap_or(0) as i32);
        let has_ask = self.has_ask();
        let tabs = pages.into_iter().map(|page| {
            let (title, glyph) = match page {
                Page::Assistant => ("Ask", Glyph::Ask),
                Page::Day => ("Today", Glyph::Day),
                Page::Music => ("Music", Glyph::Music),
                Page::Mac => ("Computer", Glyph::Computer),
                Page::Agents => ("Agents", Glyph::Agents),
            };
            Segment { title: words.say(title).into(), glyph, waits: page == Page::Agents && has_ask }
        });
        fill!(window, get_tabs, set_tabs, tabs.collect());
        window.set_is_present(self.is_present());
        let mood = match self.mood() {
            Mood::Asleep => MarkMood::Asleep,
            Mood::Awake => MarkMood::Awake,
            Mood::Thinking => MarkMood::Thinking,
            Mood::NeedsYou => MarkMood::NeedsYou,
            Mood::Happy => MarkMood::Happy,
        };
        window.set_mood(mood);
        window.global::<AssistantState>().set_mood(mood);
        window.set_theme(tint(self.engine.borrow().settings().theme));
        window.set_status(self.status());
    }

    /// The one thing that matters now.
    fn status(&self) -> Status {
        let (engine, words) = (self.engine.borrow(), self.words());
        let say = |glyph, tint, text: String, ink| Status { glyph, tint, text: text.into(), ink, ..Status::default() };
        let view = engine.assistant();
        if view.is_thinking {
            return Status { is_thinking: true, ..Status::default() };
        }
        if let Some(outcome) = view.feedback.as_ref().filter(|outcome| !outcome.is_problem()) {
            return say(Glyph::CheckCircle, palette::MINT, words.outcome(outcome), palette::MINT);
        }
        if let Some(notice) = engine.flash() {
            let (glyph, tint) = super::notices::look(notice.kind);
            let text = if notice.kind == NoticeKind::TimerFinished { words.say("Time is up") } else { notice.subject };
            return say(glyph, tint, text, palette::WHITE);
        }
        let connections = self.connections.borrow();
        match engine.focus() {
            PillFocus::AgentNeedsYou => say(Glyph::None, palette::EMBER, words.say("An agent needs you"), palette::EMBER),
            PillFocus::OnAir => say(if connections.studio().is_live { Glyph::Broadcast } else { Glyph::Record }, palette::EMBER, "OBS".into(), palette::EMBER),
            PillFocus::Call => {
                let is_muted = connections.call().is_some_and(|call| call.is_muted);
                let channel = connections.call().map(|call| shortened(&call.channel, 24)).unwrap_or_default();
                let (glyph, tint) = if is_muted { (Glyph::MicrophoneOff, palette::EMBER) } else { (Glyph::Headphones, palette::SKY) };
                say(glyph, tint, channel, palette::WHITE)
            }
            PillFocus::Timer => match engine.timer() {
                TimerState::Running { ends_at, .. } => say(Glyph::None, palette::EMBER, crate::calendar::countdown(seconds_until(ends_at)), palette::EMBER),
                _ => say(Glyph::Pause, palette::EMBER, String::new(), palette::EMBER),
            },
            PillFocus::Downloading => say(Glyph::Download, palette::SKY, self.strips.borrow().progress(), palette::WHITE),
            PillFocus::Music => {
                let title = self.music.borrow().media().map(|media| shortened(&media.reading.title, LONGEST_TITLE)).unwrap_or_default();
                Status { has_cover: true, dances: true, ..say(Glyph::None, palette::BLUSH, title, palette::WHITE) }
            }
            PillFocus::AgentsWorking => say(Glyph::Dots, palette::QUIET, words.say("Working"), palette::QUIET),
            PillFocus::Awake => match self.deadline() {
                Some(until) => say(Glyph::None, palette::QUIET, crate::calendar::countdown(seconds_until(until)), palette::QUIET),
                None if engine.state().presence_active && self.system.machine.can_nudge() => Status { dot: true, ..Status::default() },
                None => say(Glyph::Sun, palette::QUIET, String::new(), palette::QUIET),
            },
            PillFocus::Meeting | PillFocus::Idle => Status::default(),
        }
    }

    pub(super) fn animate(&self) {
        if !self.frames.running() {
            self.last_frame.set(Instant::now());
            let window = self.window.as_weak();
            self.frames.start(TimerMode::Repeated, FRAME, move || { if let Some(window) = window.upgrade() { window.invoke_frame() } });
        }
    }

    fn next_frame(&self) {
        let seconds = self.last_frame.replace(Instant::now()).elapsed().as_secs_f64();
        let moves = self.advance(seconds);
        self.draw();
        if self.is_open() {
            let height = height_around(self.open_height.get(), self.wanted_height(), moves);
            if self.open_height.replace(height) != height {
                self.place(true);
            }
        }
        if !moves {
            self.frames.stop();
            if !self.is_open() {
                self.place(false);
            }
        }
    }

    /// What the open island needs, with its bar and its shadow.
    fn wanted_height(&self) -> f64 {
        f64::from(self.window.get_open_height()).clamp(CLOSED_HEIGHT, TALLEST) + OPEN_ROOM.1
    }

    fn advance(&self, seconds: f64) -> bool {
        let mut island = self.island.borrow_mut();
        island.fit(f64::from(self.window.get_closed_width()), f64::from(self.window.get_open_height()));
        island.advance(seconds)
    }

    pub(super) fn draw(&self) {
        let frame = self.island.borrow().frame();
        self.window.set_island_width(frame.width as f32);
        self.window.set_island_height(frame.height as f32);
        self.window.set_openness(frame.openness as f32);
        self.window.set_swell(frame.swell as f32);
        self.window.set_outline(frame.outline.into());
    }

    /// The window is only a little bigger than the island: what is around it stays clickable.
    pub(super) fn place(&self, is_open: bool) {
        if self.system.pretends {
            return;
        }
        let frame = self.island.borrow().frame();
        let (width, height) = if is_open { (ISLAND_WIDTH + 2.0 * SHOULDER + OPEN_ROOM.0, self.open_height.get()) } else { (frame.width.max(f64::from(self.window.get_closed_width())) + PEEK_ROOM.0, CLOSED_HEIGHT + PEEK_ROOM.1) };
        let window = self.window.window();
        window.set_size(LogicalSize::new(width as f32, height as f32));
        let place = window.with_winit_window(|window| {
            let screen = window.primary_monitor().or_else(|| window.current_monitor())?;
            let left = (f64::from(screen.size().width) - width * screen.scale_factor()) / 2.0;
            Some(PhysicalPosition::new(screen.position().x + left as i32, screen.position().y))
        });
        if let Some(place) = place.flatten() {
            window.set_position(place);
        }
    }

    /// Ctrl+Alt+K opens and closes the island. The app works without shortcuts, for instance when another one has them.
    #[cfg(any(windows, target_os = "linux"))]
    pub(super) fn listen_to_shortcuts(self: &Rc<Self>) -> Option<global_hotkey::GlobalHotKeyManager> {
        use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState, hotkey::{Code, HotKey, Modifiers}};
        let manager = GlobalHotKeyManager::new().inspect_err(|error| eprintln!("Shortcuts are not available: {error}")).ok()?;
        let keys = [Code::KeyK, Code::KeyA, Code::KeyM].map(|code| HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), code));
        for key in keys {
            if let Err(error) = manager.register(key) {
                eprintln!("{key} is not available: {error}");
            }
        }
        let (sender, mut presses) = tokio::sync::mpsc::unbounded_channel();
        GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
            if event.state == HotKeyState::Pressed {
                let _ = sender.send(event.id);
            }
        }));
        let weak = Rc::downgrade(self);
        let listening = slint::spawn_local(async move {
            while let Some(id) = presses.recv().await {
                let Some(app) = weak.upgrade() else { break };
                match keys.iter().position(|key| key.id() == id) {
                    Some(0) if app.is_open() && !app.is_passive.get() => app.collapse(),
                    Some(0) => app.expand(true),
                    Some(1) if app.engine.borrow().settings().awake_shortcut => { app.engine.borrow_mut().toggle(); app.refresh() }
                    Some(2) if app.engine.borrow().settings().microphone_shortcut => app.switch_microphone(),
                    _ => {}
                }
            }
        });
        listening.ok()?;
        Some(manager)
    }
}

/// Writes in a window what every window draws with.
pub(super) fn draw_shapes<'a, T: ComponentHandle>(window: &'a T, has_motion: bool)
where
    Shapes<'a>: Global<'a, T>,
    Motion<'a>: Global<'a, T>,
{
    let (shapes, motion) = (window.global::<Shapes>(), window.global::<Motion>());
    shapes.set_upper(commands(&mark_piece(MarkPiece::Upper)).into());
    shapes.set_lower(commands(&mark_piece(MarkPiece::Lower)).into());
    shapes.set_petal(crate::features::petal().into());
    motion.set_reduced(!has_motion);
    motion.on_letters(|text| list(text.chars().map(|letter| letter.to_string().into())));
}

/// Tint of the open island.
pub(super) fn tint(theme: Theme) -> slint::Color {
    match theme {
        Theme::Black => palette::BLACK,
        Theme::Graphite => palette::GRAPHITE,
        Theme::Dusk => palette::DUSK,
        Theme::Ocean => palette::OCEAN,
        Theme::Forest => palette::FOREST,
        Theme::Orchid => palette::ORCHID,
    }
}

/// Name, picture and color of a piece.
pub(super) fn piece(module: Module) -> (&'static str, Glyph, slint::Color) {
    match module {
        Module::Today => ("Today", Glyph::Day, palette::EMBER),
        Module::Music => ("Music", Glyph::Music, palette::BLUSH),
        Module::Focus => ("Focus", Glyph::Timer, palette::SUN),
        Module::Presence => ("Computer", Glyph::Computer, palette::SKY),
        Module::Agents => ("Agents", Glyph::Agents, palette::MINT),
    }
}

/// Whole seconds left, counted the way a clock shows them.
pub(super) fn seconds_until(at: Timestamp) -> u64 {
    u64::try_from(at.as_second() - Timestamp::now().as_second()).unwrap_or(0)
}

fn shortened(text: &str, most: usize) -> String {
    if text.chars().count() <= most { text.into() } else { text.chars().take(most - 1).chain(['…']).collect() }
}

/// Keeps the picture of what plays in the closed island too.
pub(super) fn set_cover(window: &AppWindow, cover: slint::Image) {
    let state = window.global::<MusicState>();
    state.set_halo(crate::features::halo::halo(&cover));
    state.set_cover(cover);
}
