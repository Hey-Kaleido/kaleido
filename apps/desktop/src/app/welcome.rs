//! The first minutes: a greeting written by hand, the name, the pieces and the agents.
use super::{App, when, window::draw_shapes};
use crate::{features::{aurora, handwriting_until}, platform::prefers_no_motion, ui::{AgentState, SettingsState, WelcomePage, WelcomeState, WelcomeWindow}};
use kaleido_domain::Module;
use slint::{CloseRequestResponse, ComponentHandle, Timer, TimerMode};
use std::{rc::Rc, time::{Duration, Instant}};

const FRAME: Duration = Duration::from_millis(16);
const LIGHT_FRAME: Duration = Duration::from_millis(33);
const PAUSE: f64 = 0.5;
const WRITING: f64 = 3.0;
const EXPLAINED: f64 = PAUSE + WRITING;
const AWAKE: f64 = EXPLAINED + 0.7;
/// Longer words are written with a thinner pen.
const SHORT_WORD: usize = 5;

/// The greeting on its way.
#[derive(Default)]
pub struct Part {
    page: usize,
    pen: Timer,
    light: Timer,
}

impl App {
    /// Shows the welcome from its first page.
    pub fn show_welcome(self: &Rc<Self>) {
        let window = match WelcomeWindow::new() {
            Ok(window) => window,
            Err(error) => return eprintln!("Kaleido could not show its welcome: {error}"),
        };
        self.speak(|| {});
        draw_shapes(&window, !prefers_no_motion());
        let agents = window.global::<AgentState>();
        when!(self, agents.on_connected, |app, id| app.window.global::<AgentState>().invoke_connected(id));
        let weak = window.as_weak();
        self.connect_choices(&window.global::<SettingsState>(), move || weak.upgrade().map(|window| window.global::<SettingsState>().get_name()));
        let state = window.global::<WelcomeState>();
        when!(self, state.on_moved, |app, step| app.move_welcome(step));
        // Closing it early keeps it for the next time; the app would be invisible without it.
        window.window().on_close_requested(|| { let _ = slint::quit_event_loop(); CloseRequestResponse::HideWindow });
        *self.welcome.borrow_mut() = Some(window.clone_strong());
        self.greeting.borrow_mut().page = 0;
        self.write_fields();
        self.show_welcome_page();
        self.refresh();
        let (weak, since) = (window.as_weak(), Instant::now());
        let shine = move || {
            let Some(window) = weak.upgrade() else { return };
            let state = window.global::<WelcomeState>();
            if matches!(state.get_page(), WelcomePage::Hello | WelcomePage::Ready) {
                state.set_aurora(aurora(since.elapsed().as_secs_f32()));
            }
        };
        shine();
        if !prefers_no_motion() {
            self.greeting.borrow().light.start(TimerMode::Repeated, LIGHT_FRAME, shine);
        }
        if !self.system.pretends && let Err(error) = window.show() {
            eprintln!("Kaleido could not show its welcome: {error}");
        }
        self.write_greeting();
    }

    /// The welcome window, for pictures.
    pub fn welcome_window(&self) -> Option<WelcomeWindow> {
        self.welcome.borrow().as_ref().map(WelcomeWindow::clone_strong)
    }

    fn welcome_pages(&self) -> Vec<WelcomePage> {
        let kept = self.engine.borrow().settings().modules.clone();
        [(WelcomePage::Hello, None), (WelcomePage::You, None), (WelcomePage::Presence, Some(Module::Presence)), (WelcomePage::Agents, Some(Module::Agents)), (WelcomePage::Ready, None)]
            .into_iter().filter(|(_, module)| module.is_none_or(|module| kept.contains(&module))).map(|(page, _)| page).collect()
    }

    /// Goes to the next page or the one before.
    pub fn move_welcome(self: &Rc<Self>, step: i32) {
        let page = self.greeting.borrow().page as i32 + step;
        if page as usize >= self.welcome_pages().len() && page > 0 {
            return self.end_welcome();
        }
        self.greeting.borrow_mut().page = page.max(0) as usize;
        self.show_welcome_page();
        self.refresh();
    }

    fn show_welcome_page(&self) {
        let (pages, page) = (self.welcome_pages(), self.greeting.borrow().page);
        if let Some(window) = &*self.welcome.borrow() {
            let state = window.global::<WelcomeState>();
            state.set_moves_forward(page as i32 >= state.get_step());
            state.set_page(pages[page.min(pages.len() - 1)]);
            state.set_step(page as i32);
            state.set_steps(pages.len() as i32);
        }
    }

    fn end_welcome(self: &Rc<Self>) {
        self.choices.borrow_mut().is_welcomed = true;
        self.save_choices();
        if let Some(window) = self.welcome.take() {
            let _ = window.hide();
        }
        self.greeting.borrow().light.stop();
        self.refresh();
        self.place(false);
    }

    fn write_greeting(self: &Rc<Self>) {
        let word = self.words().say("Hello");
        let Some(window) = self.welcome.borrow().as_ref().map(WelcomeWindow::as_weak) else { return };
        if let Some(window) = window.upgrade() {
            let state = window.global::<WelcomeState>();
            state.set_word(word.as_str().into());
            state.set_pen(if word.chars().count() > SHORT_WORD { 10.0 } else { 13.0 });
        }
        let since = Instant::now();
        let is_still = prefers_no_motion();
        let write = move || {
            let Some(window) = window.upgrade() else { return true };
            let state = window.global::<WelcomeState>();
            let seconds = if is_still { AWAKE } else { since.elapsed().as_secs_f64() };
            let part = eased(((seconds - PAUSE) / WRITING).clamp(0.0, 1.0));
            state.set_greeting(handwriting_until(&word, part).unwrap_or_default().into());
            state.set_is_explained(seconds >= EXPLAINED);
            state.set_is_awake(seconds >= AWAKE);
            seconds >= AWAKE
        };
        if write() {
            return;
        }
        let weak = Rc::downgrade(self);
        self.greeting.borrow().pen.start(TimerMode::Repeated, FRAME, move || {
            if let (true, Some(app)) = (write(), weak.upgrade()) {
                app.greeting.borrow().pen.stop();
            }
        });
    }
}

/// The curve of the hand: Bézier from 0, 0 to 1, 1 through (0.45, 0.05) and (0.35, 1).
fn eased(time: f64) -> f64 {
    let curve = |one: f64, two: f64, at: f64| 3.0 * one * at * (1.0 - at).powi(2) + 3.0 * two * at.powi(2) * (1.0 - at) + at.powi(3);
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..30 {
        let middle = (low + high) / 2.0;
        if curve(0.45, 0.35, middle) < time { low = middle } else { high = middle }
    }
    curve(0.05, 1.0, (low + high) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::eased;

    #[test]
    fn the_hand_starts_and_ends_slowly() {
        assert!(eased(0.0) < 1e-6 && eased(1.0) > 1.0 - 1e-6);
        assert!(eased(0.1) < 0.1 && eased(0.9) > 0.9);
    }
}
