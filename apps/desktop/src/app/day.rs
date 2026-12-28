//! The day: greeting, focus timer and the pieces of the week.
use super::{App, fill, when, window::seconds_until};
use crate::{calendar::countdown, palette, ui::{DayState, WeekDay}};
use jiff::{Timestamp, tz::TimeZone};
use kaleido_domain::{Module, Page, PieceKind, TimerState};
use slint::{Color, ComponentHandle};
use std::rc::Rc;

impl App {
    pub(super) fn connect_day(self: &Rc<Self>) {
        let state = self.window.global::<DayState>();
        when!(self, state.on_started, |app, minutes| { app.engine.borrow_mut().start_timer(minutes as u32); app.refresh() });
        when!(self, state.on_toggled, |app| { app.engine.borrow_mut().toggle_timer(); app.refresh() });
        when!(self, state.on_stopped, |app| { app.engine.borrow_mut().stop_timer(); app.refresh() });
    }

    /// Opens the day once a day, when the user is there and nothing else asks for them.
    pub(super) fn greet(self: &Rc<Self>) {
        let can_greet = self.is_present() && !self.system.pretends && !self.is_open() && !self.has_ask() && self.pages().contains(&Page::Day);
        if can_greet && self.engine.borrow_mut().take_brief() {
            self.ask_attention(Page::Day);
        }
    }

    pub(super) fn show_day(&self) {
        let (state, words, calendar, engine) = (self.window.global::<DayState>(), self.words(), self.calendar(), self.engine.borrow());
        let now = engine.now();
        let hello = words.say(match now.hour() {
            5..12 => "Good morning",
            12..19 => "Good afternoon",
            _ => "Good evening",
        });
        let name = engine.settings().name.trim();
        state.set_greeting(if name.is_empty() { hello } else { format!("{hello}, {name}") }.into());
        state.set_date(calendar.day(now.date()).into());
        state.set_has_timer(engine.settings().modules.contains(&Module::Focus));
        let (left, total) = match engine.timer() {
            TimerState::Off => (0, 0),
            TimerState::Running { ends_at, total_seconds } => (seconds_until(ends_at), total_seconds),
            TimerState::Paused { left_seconds, total_seconds } => (u64::from(left_seconds), total_seconds),
        };
        state.set_is_on(total > 0);
        state.set_is_running(matches!(engine.timer(), TimerState::Running { .. }));
        state.set_left(countdown(left).into());
        state.set_fraction(if total > 0 { left as f32 / total as f32 } else { 0.0 });
        let week = engine.week();
        let count: usize = week.iter().map(|day| day.pieces.len()).sum();
        state.set_has_week(false);
        state.set_week_title(if count == 0 { words.say("Your week starts here") } else { words.count("%lld pieces this week", count) }.into());
        let days = week.iter().map(|day| {
            let date = day.starts_at.to_zoned_datetime(TimeZone::system()).date();
            let ink = |index: usize| day.pieces.iter().skip(index).step_by(LEAVES).next_back().map_or(EMPTY, |kind| tint(*kind));
            WeekDay {
                letter: calendar.letter(date).into(),
                name: calendar.weekday(date).into(),
                pieces: words.count("%lld pieces", day.pieces.len()).into(),
                is_today: day.is_today,
                is_ahead: day.is_ahead,
                one: ink(0),
                two: ink(1),
                three: ink(2),
                four: ink(3),
            }
        });
        fill!(state, get_week, set_week, days.collect());
    }

    /// When a session of the user ends, if it does.
    pub(super) fn deadline(&self) -> Option<Timestamp> {
        self.engine.borrow().state().reasons.iter().find_map(|reason| match reason {
            kaleido_domain::AwakeReason::Manual { until } => *until,
            _ => None,
        })
    }
}

/// A day with more pieces than leaves shows the latest of each.
const LEAVES: usize = 4;
const EMPTY: Color = Color::from_argb_encoded(0x17FF_FFFF);

fn tint(kind: PieceKind) -> Color {
    match kind {
        PieceKind::Focus => palette::SUN,
        PieceKind::Todo => palette::EMBER,
        PieceKind::Agent => palette::MINT,
        PieceKind::Meeting => palette::SKY,
    }
}
