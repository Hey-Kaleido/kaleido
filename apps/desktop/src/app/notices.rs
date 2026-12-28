//! News that wait until the user dismisses them.
use super::{App, fill, when};
use crate::{palette, ui::{Glyph, NoticeRow, NoticeState}, words::Words};
use kaleido_domain::{Notice, NoticeKind, Page};
use slint::{Color, ComponentHandle};
use std::rc::Rc;

impl App {
    pub(super) fn connect_notices(self: &Rc<Self>) {
        let state = self.window.global::<NoticeState>();
        when!(self, state.on_reviewed, |app| app.show_page(Page::Agents));
        when!(self, state.on_opened, |app, id| {
            let page = app.engine.borrow().notices().iter().find(|notice| notice.id == id as u64).map(|notice| notice.kind.page());
            app.engine.borrow_mut().dismiss_notice(id as u64);
            page.map(|page| app.show_page(page))
        });
        when!(self, state.on_dismissed, |app, id| { app.engine.borrow_mut().dismiss_notice(id as u64); app.refresh() });
        when!(self, state.on_cleared, |app| { app.engine.borrow_mut().clear_notices(); app.refresh() });
    }

    pub(super) fn show_notices(&self) {
        let (state, words, calendar) = (self.window.global::<NoticeState>(), self.words(), self.calendar());
        let notices = self.engine.borrow().notices();
        // The page of the agents already shows the request.
        state.set_ask(if self.page.get() == Page::Agents { String::new() } else { self.ask_line() }.into());
        state.set_count(notices.len() as i32);
        state.set_has_unseen(notices.iter().any(|notice| !notice.is_seen));
        fill!(state, get_rows, set_rows, notices.iter().map(|notice| {
            let (glyph, tint) = look(notice.kind);
            NoticeRow { id: notice.id as i32, glyph, tint, text: text(notice, &words).into(), detail: notice.detail.as_str().into(), time: calendar.clock(notice.at).into() }
        }).collect());
    }
}

fn text(notice: &Notice, words: &Words) -> String {
    match notice.kind {
        NoticeKind::TimerFinished => words.say("Time is up"),
        NoticeKind::AgentFinished => words.fill("%@ finished", &[&notice.subject]),
        NoticeKind::AgentFailed => words.fill("%@ stopped", &[&notice.subject]),
        NoticeKind::AgentWaitsInTerminal => words.fill("%@ waits for you in the terminal", &[&notice.subject]),
    }
}

/// Picture and color of a kind of news.
pub(super) fn look(kind: NoticeKind) -> (Glyph, Color) {
    match kind {
        NoticeKind::TimerFinished => (Glyph::Timer, palette::EMBER),
        NoticeKind::AgentFinished => (Glyph::CheckCircle, palette::MINT),
        NoticeKind::AgentFailed => (Glyph::Error, palette::RED),
        NoticeKind::AgentWaitsInTerminal => (Glyph::Agents, palette::EMBER),
    }
}
