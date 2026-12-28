//! Keeping the computer awake, and its quick controls.
use super::{App, fill, when, window::seconds_until};
use crate::{calendar::{Calendar, countdown, length}, features::weekday, ports::{Loudness, Refusal, Switches}, ui::{ComputerState, Control, ControlRow, Glyph, Power, Segment, SettingsPage}, words::Words};
use kaleido_domain::{Appearance, AwakeReason, AwakeSpan, WorkHours};
use slint::ComponentHandle;
use std::rc::Rc;

/// What the controls said last.
#[derive(Default)]
pub struct Part {
    switches: Switches,
    loudness: Option<Loudness>,
    is_microphone_muted: Option<bool>,
    problem: Option<String>,
    is_setting: bool,
    wanted: Option<f64>,
}

impl App {
    pub(super) fn connect_computer(self: &Rc<Self>) {
        let state = self.window.global::<ComputerState>();
        when!(self, state.on_toggled, |app| { app.engine.borrow_mut().toggle(); app.refresh() });
        when!(self, state.on_extended, |app| { app.engine.borrow_mut().extend(); app.refresh() });
        when!(self, state.on_span_chosen, |app, index| {
            let span = app.engine.borrow().settings().spans().get(index as usize).copied();
            if let Some(span) = span { app.engine.borrow_mut().start(span) }
            app.refresh()
        });
        when!(self, state.on_until_changed, |app, minute| { app.engine.borrow_mut().set_until(minute as u16); app.refresh() });
        when!(self, state.on_volume_changed, |app, level| app.set_volume(f64::from(level)));
        when!(self, state.on_muted, |app| {
            let (sound, on) = (app.system.sound.clone(), !app.computer.borrow().loudness.unwrap_or_default().is_muted);
            app.control(move || sound.mute(on))
        });
        when!(self, state.on_pressed, |app, control| app.press(control));
        when!(self, state.on_hours_toggled, |app| { app.prefer(|settings| settings.work_hours_enabled = !settings.work_hours_enabled); app.refresh() });
        when!(self, state.on_hours_edited, |app| app.show_settings(Some(SettingsPage::Presence)));
    }

    pub(super) fn tick_computer(self: &Rc<Self>) {
        if self.is_open() && self.page.get() == kaleido_domain::Page::Mac {
            self.read_controls();
        }
    }

    /// Reads the controls again.
    pub fn read_controls(self: &Rc<Self>) {
        let (machine, sound) = (self.system.machine.clone(), self.system.sound.clone());
        self.aside(move || (machine.switches(), sound.loudness(), sound.is_microphone_muted()), |app, (switches, loudness, is_microphone_muted)| {
            let mut part = app.computer.borrow_mut();
            part.switches = switches;
            part.is_microphone_muted = is_microphone_muted;
            // The slider in the hand of the user wins over what was read before.
            if !part.is_setting {
                part.loudness = loudness;
            }
            drop(part);
            app.show_computer();
        });
    }

    fn set_volume(self: &Rc<Self>, level: f64) {
        {
            let mut part = self.computer.borrow_mut();
            part.wanted = Some(level);
            let is_muted = part.loudness.is_some_and(|now| now.is_muted) && level <= 0.0;
            part.loudness = Some(Loudness { level, is_muted });
            if std::mem::replace(&mut part.is_setting, true) {
                drop(part);
                return self.show_computer();
            }
        }
        self.show_computer();
        self.make_level();
    }

    fn make_level(self: &Rc<Self>) {
        let Some(level) = self.computer.borrow_mut().wanted.take() else {
            self.computer.borrow_mut().is_setting = false;
            return;
        };
        let sound = self.system.sound.clone();
        self.aside(move || sound.set_level(level).and_then(|()| if level > 0.0 { sound.mute(false) } else { Ok(()) }), |app, result| {
            let problem = result.err().map(|refusal| app.explain(&refusal));
            app.computer.borrow_mut().problem = problem;
            app.make_level();
            app.show_computer();
        });
    }

    fn press(self: &Rc<Self>, control: Control) {
        let (machine, sound) = (self.system.machine.clone(), self.system.sound.clone());
        let Part { switches, is_microphone_muted, .. } = *self.computer.borrow();
        self.control(move || match control {
            Control::Wifi => machine.set_wifi(switches.wifi != Some(true)),
            Control::Bluetooth => machine.open_bluetooth(),
            Control::Microphone => sound.mute_microphone(is_microphone_muted != Some(true)),
            Control::Dark => machine.set_look(if switches.dark == Some(true) { Appearance::Light } else { Appearance::Dark }),
            Control::Screenshot => machine.screenshot(),
            Control::Display => machine.sleep_display(),
        });
    }

    fn control(self: &Rc<Self>, order: impl FnOnce() -> Result<(), Refusal> + Send + 'static) {
        self.aside(order, |app, result| {
            let problem = result.err().map(|refusal| app.explain(&refusal));
            app.computer.borrow_mut().problem = problem;
            app.read_controls();
        });
    }

    fn summary(&self) -> String {
        let (engine, words) = (self.engine.borrow(), self.words());
        match engine.state().reasons.first() {
            None => words.say("Your computer can sleep"),
            Some(AwakeReason::Manual { until: None }) => words.say("Until you turn it off"),
            Some(AwakeReason::Manual { until: Some(until) }) => words.fill("Until %@", &[&self.calendar().clock(*until)]),
            Some(AwakeReason::App { name }) => words.fill("While %@ is open", &[name]),
            Some(AwakeReason::WorkHours) => words.say("During your work hours"),
            Some(AwakeReason::Agents) => words.say("While your agents are working"),
        }
    }

    pub(super) fn show_computer(&self) {
        let (state, words, calendar, engine) = (self.window.global::<ComputerState>(), self.words(), self.calendar(), self.engine.borrow());
        let settings = engine.settings();
        let is_manual = engine.state().reasons.iter().any(|reason| matches!(reason, AwakeReason::Manual { .. }));
        state.set_is_awake(engine.state().is_awake());
        state.set_is_manual(is_manual);
        state.set_title(words.say(if engine.state().is_awake() { "Awake" } else { "Off" }).into());
        state.set_summary(self.summary().into());
        state.set_countdown(self.deadline().map(|until| countdown(seconds_until(until))).unwrap_or_default().into());
        state.set_extend_minutes(settings.extend_minutes as i32);
        let spans = settings.spans();
        state.set_span(spans.iter().position(|span| is_manual && *span == settings.last_span).map_or(-1, |index| index as i32));
        let titles = spans.iter().map(|span| match span {
            AwakeSpan::Indefinite => words.say("Always"),
            AwakeSpan::Minutes(minutes) => length(*minutes),
            AwakeSpan::UntilMinute(minute) => calendar.minute(*minute),
        });
        fill!(state, get_spans, set_spans, titles.map(|title| Segment { title: title.into(), glyph: Glyph::None, waits: false }).collect());
        state.set_picks_hour(is_manual && matches!(settings.last_span, AwakeSpan::UntilMinute(_)));
        state.set_until_minute(settings.until_minute.into());
        state.set_until(calendar.minute(settings.until_minute).into());
        state.set_hours(hours(&settings.work_hours, &words, &calendar).into());
        state.set_hours_on(settings.work_hours_enabled);
        let part = self.computer.borrow();
        state.set_problem(part.problem.clone().unwrap_or_default().into());
        state.set_has_volume(part.loudness.is_some());
        state.set_volume(part.loudness.unwrap_or_default().level as f32);
        state.set_is_muted(part.loudness.is_some_and(|now| now.is_muted));
        fill!(state, get_controls, set_controls, controls(&part, &words));
    }
}

fn controls(part: &Part, words: &Words) -> Vec<ControlRow> {
    let power = |on: bool| if on { Power::On } else { Power::Off };
    let row = |control, title: &str, glyph, power| ControlRow { control, title: words.say(title).into(), glyph, power };
    let mut rows = Vec::new();
    rows.extend(part.switches.wifi.map(|on| row(Control::Wifi, "Wi-Fi", if on { Glyph::Wifi } else { Glyph::WifiOff }, power(on))));
    rows.push(row(Control::Bluetooth, "Bluetooth", Glyph::Bluetooth, Power::Action));
    rows.extend(part.is_microphone_muted.map(|muted| row(Control::Microphone, "Microphone", if muted { Glyph::MicrophoneOff } else { Glyph::Microphone }, power(!muted))));
    rows.extend(part.switches.dark.map(|on| row(Control::Dark, "Dark mode", Glyph::Contrast, power(on))));
    rows.push(row(Control::Screenshot, "Screenshot", Glyph::Screenshot, Power::Action));
    rows.push(row(Control::Display, "Screen off", Glyph::Display, Power::Action));
    rows
}

/// "Mon, Tue · 9:00 – 18:00".
fn hours(hours: &WorkHours, words: &Words, calendar: &Calendar) -> String {
    if hours.weekdays.is_empty() {
        return words.say("No days chosen");
    }
    let mut days = hours.weekdays.clone();
    days.sort_unstable();
    let days = calendar.weekdays(days.into_iter().map(weekday));
    format!("{days} · {}", calendar.minutes(hours.start_minute, hours.end_minute))
}
