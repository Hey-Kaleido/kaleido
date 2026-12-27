use jiff::Timestamp;

const MEETING_LEAD_SECONDS: i64 = 15 * 60;
const MEETING_GRACE_SECONDS: i64 = 5 * 60;

/// Everything competing for the pill.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PillInputs {
    /// Start of the next event, if any.
    pub next_event_start: Option<Timestamp>,
    /// Whether the screen is being recorded or shown live.
    pub on_air: bool,
    /// Whether the user is in a voice call.
    pub in_call: bool,
    /// Whether a file is being downloaded.
    pub downloading: bool,
    /// Whether music is playing.
    pub music_playing: bool,
    /// Whether the computer is kept awake.
    pub awake: bool,
    /// Whether a timer is running or paused.
    pub timer_on: bool,
    /// Whether an agent is blocked.
    pub agent_needs_you: bool,
    /// Whether an agent is working.
    pub agents_working: bool,
}

/// The single thing the collapsed pill shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PillFocus {
    /// An agent is blocked.
    AgentNeedsYou,
    /// The screen is being recorded or shown live.
    OnAir,
    /// A meeting is about to start.
    Meeting,
    /// A voice call is under way.
    Call,
    /// A timer is on.
    Timer,
    /// A file is being downloaded.
    Downloading,
    /// Music is playing.
    Music,
    /// Agents are working.
    AgentsWorking,
    /// The computer is kept awake.
    Awake,
    /// Nothing to show.
    Idle,
}

/// Picks the most urgent input at `now`.
pub fn pill_focus(inputs: PillInputs, now: Timestamp) -> PillFocus {
    let near = inputs.next_event_start.is_some_and(|start| {
        let left = start.as_second() - now.as_second();
        (-MEETING_GRACE_SECONDS..=MEETING_LEAD_SECONDS).contains(&left)
    });
    match inputs {
        PillInputs { agent_needs_you: true, .. } => PillFocus::AgentNeedsYou,
        // Nobody should forget that others may see the screen.
        PillInputs { on_air: true, .. } => PillFocus::OnAir,
        _ if near => PillFocus::Meeting,
        PillInputs { in_call: true, .. } => PillFocus::Call,
        PillInputs { timer_on: true, .. } => PillFocus::Timer,
        // It ends soon, and the music will still be there.
        PillInputs { downloading: true, .. } => PillFocus::Downloading,
        PillInputs { music_playing: true, .. } => PillFocus::Music,
        PillInputs { agents_working: true, .. } => PillFocus::AgentsWorking,
        PillInputs { awake: true, .. } => PillFocus::Awake,
        _ => PillFocus::Idle,
    }
}
