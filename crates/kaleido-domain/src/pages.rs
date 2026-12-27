//! Pages of the open island, where each piece of news leads, and the expression of the mark.
use crate::{Module, NoticeKind, PillFocus};

/// A page of the open island.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Page {
    /// Requests by text or voice.
    Assistant,
    /// Events and reminders.
    Day,
    /// Now playing.
    Music,
    /// Focus timer.
    Timer,
    /// Awake sessions and chat presence.
    Presence,
    /// Coding agents.
    Agents,
}

impl Page {
    /// Every page, in navigation order.
    pub const ALL: [Self; 6] = [Self::Assistant, Self::Day, Self::Music, Self::Timer, Self::Presence, Self::Agents];
}

impl Module {
    /// Page that shows the piece.
    pub fn page(self) -> Page {
        match self {
            Self::Today => Page::Day,
            Self::Music => Page::Music,
            Self::Focus => Page::Timer,
            Self::Presence => Page::Presence,
            Self::Agents => Page::Agents,
        }
    }
}

impl NoticeKind {
    /// Page with more about it.
    pub fn page(self) -> Page {
        if self == Self::TimerFinished { Page::Timer } else { Page::Agents }
    }
}

impl PillFocus {
    /// Page about what the closed island shows; none when any will do.
    pub fn page(self) -> Option<Page> {
        match self {
            Self::Meeting => Some(Page::Day),
            Self::Music => Some(Page::Music),
            Self::Timer => Some(Page::Timer),
            Self::AgentNeedsYou | Self::AgentsWorking => Some(Page::Agents),
            Self::OnAir | Self::Call | Self::Downloading => Some(Page::Assistant),
            Self::Awake | Self::Idle => None,
        }
    }
}

/// Pages on the navigation bar: the ones the user keeps, plus agents while one waits.
pub fn pages(kept: &[Module], agent_waits: bool) -> Vec<Page> {
    let is_kept = |page| page == Page::Assistant || kept.iter().any(|module| module.page() == page) || page == Page::Agents && agent_waits;
    Page::ALL.into_iter().filter(|page| is_kept(*page)).collect()
}

/// Page to open: a request first, then the news, then where the user left off.
pub fn page_to_open(last: Page, kept: &[Module], agent_waits: bool, news: Option<NoticeKind>) -> Page {
    let page = if agent_waits { Page::Agents } else { news.map_or(last, NoticeKind::page) };
    if pages(kept, agent_waits).contains(&page) { page } else { Page::Assistant }
}

/// Expression of the mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    /// Dimmed, with the leaves drawn in.
    Asleep,
    /// The whole letter.
    Awake,
    /// The leaves turn like a kaleidoscope.
    Thinking,
    /// The upper leaf beats until the user answers.
    NeedsYou,
    /// The leaves pop open once.
    Happy,
}

/// Everything the mark reacts to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MoodSigns {
    /// A request is being heard, carried out or answered.
    pub is_busy: bool,
    /// An agent, a proposal or a problem waits for the user.
    pub waits_for_user: bool,
    /// The result of a request is on screen.
    pub has_result: bool,
    /// News the closed island spells out.
    pub news: Option<NoticeKind>,
    /// Something goes on, or the island is open.
    pub is_active: bool,
}

/// The most urgent expression.
pub fn mood(signs: MoodSigns) -> Mood {
    match signs {
        MoodSigns { is_busy: true, .. } => Mood::Thinking,
        MoodSigns { waits_for_user: true, .. } => Mood::NeedsYou,
        MoodSigns { has_result: true, .. } | MoodSigns { news: Some(NoticeKind::AgentFinished | NoticeKind::TimerFinished), .. } => Mood::Happy,
        MoodSigns { is_active: true, .. } => Mood::Awake,
        _ => Mood::Asleep,
    }
}
