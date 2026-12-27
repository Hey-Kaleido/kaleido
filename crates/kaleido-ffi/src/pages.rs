//! Navigation and expression of the island exposed to the native apps.
use kaleido_domain::{Module, Mood, MoodSigns, NoticeKind, Page, PillFocus};

#[uniffi::remote(Enum)]
pub enum Page {
    Assistant,
    Day,
    Music,
    Timer,
    Presence,
    Agents,
}

#[uniffi::remote(Enum)]
pub enum Mood {
    Asleep,
    Awake,
    Thinking,
    NeedsYou,
    Happy,
}

#[uniffi::remote(Record)]
pub struct MoodSigns {
    pub is_busy: bool,
    pub waits_for_user: bool,
    pub has_result: bool,
    pub news: Option<NoticeKind>,
    pub is_active: bool,
}

/// Every page, in navigation order.
#[uniffi::export]
pub fn all_pages() -> Vec<Page> {
    Page::ALL.to_vec()
}

/// Pages on the navigation bar: the ones the user keeps, plus agents while one waits.
#[uniffi::export]
pub fn pages_shown(kept: Vec<Module>, agent_waits: bool) -> Vec<Page> {
    kaleido_domain::pages(&kept, agent_waits)
}

/// Page to open: a request first, then the news, then where the user left off.
#[uniffi::export]
pub fn page_to_open(last: Page, kept: Vec<Module>, agent_waits: bool, news: Option<NoticeKind>) -> Page {
    kaleido_domain::page_to_open(last, &kept, agent_waits, news)
}

/// Page that shows a piece of the app.
#[uniffi::export]
pub fn module_page(module: Module) -> Page {
    module.page()
}

/// Page with more about some news.
#[uniffi::export]
pub fn notice_page(kind: NoticeKind) -> Page {
    kind.page()
}

/// Page about what the closed island shows; none when any will do.
#[uniffi::export]
pub fn focus_page(focus: PillFocus) -> Option<Page> {
    focus.page()
}

/// The most urgent expression of the mark.
#[uniffi::export]
pub fn pick_mood(signs: MoodSigns) -> Mood {
    kaleido_domain::mood(signs)
}
