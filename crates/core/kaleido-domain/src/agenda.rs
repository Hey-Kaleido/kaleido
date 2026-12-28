use jiff::{Timestamp, ZonedDateTime};

const CALL_HOSTS: [&str; 5] = ["teams.microsoft.com", "teams.live.com", "zoom.us", "meet.google.com", "webex.com"];
const GRACE_SECONDS: i64 = 5 * 60;

/// Days of events to read, today included: the next one may be tomorrow.
pub const EVENT_DAYS: u32 = 2;
/// Days of reminders to read, today included. Overdue ones always count.
pub const TODO_DAYS: u32 = 1;

/// A calendar event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meeting {
    /// Unique per occurrence, also for repeating events.
    pub id: String,
    /// Event name.
    pub title: String,
    /// When it starts.
    pub start: Timestamp,
    /// When it ends.
    pub end: Timestamp,
    /// True for events without a time.
    pub is_all_day: bool,
    /// Link to the video call, if one was found.
    pub join_url: Option<String>,
}

/// An unfinished reminder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Todo {
    /// Identifier in the reminders store.
    pub id: String,
    /// What to do.
    pub title: String,
    /// Due date, if any.
    pub due: Option<Timestamp>,
    /// False when only the day matters.
    pub has_time: bool,
}

/// The next timed event, including one that began moments ago.
pub fn next_meeting(meetings: &[Meeting], now: Timestamp) -> Option<&Meeting> {
    meetings
        .iter()
        .filter(|meeting| !meeting.is_all_day && meeting.end > now && now.as_second() - meeting.start.as_second() < GRACE_SECONDS)
        .min_by_key(|meeting| meeting.start)
}

/// Whether an event with a time is under way.
pub fn in_meeting(meetings: &[Meeting], now: Timestamp) -> bool {
    meetings.iter().any(|meeting| !meeting.is_all_day && meeting.start <= now && now < meeting.end)
}

/// Events of today that have not ended.
pub fn remaining_today<'a>(meetings: &'a [Meeting], now: &ZonedDateTime) -> Vec<&'a Meeting> {
    let today = |at: Timestamp| at.to_zoned_datetime(now.time_zone().clone()).date() == now.date();
    meetings.iter().filter(|meeting| meeting.end > now.timestamp() && (meeting.start <= now.timestamp() || today(meeting.start))).collect()
}

/// First video-call link among an event's free-form fields.
pub fn find_call_link(fields: &[String]) -> Option<String> {
    fields.iter().find_map(|field| links(field).find(|link| is_call(link)).map(str::to_owned))
}

fn links(text: &str) -> impl Iterator<Item = &str> {
    text.match_indices("https://").map(|(start, _)| {
        let rest = &text[start..];
        let end = rest.find(|letter: char| letter.is_whitespace() || "<>\"'".contains(letter)).unwrap_or(rest.len());
        rest[..end].trim_end_matches(['.', ',', ';', ')', ']'])
    })
}

fn is_call(link: &str) -> bool {
    let authority = link["https://".len()..].split(['/', '?', '#', '\\']).next().unwrap_or_default().to_lowercase();
    // A user part could disguise the real host.
    if authority.contains('@') {
        return false;
    }
    let host = authority.split(':').next().unwrap_or_default();
    CALL_HOSTS.iter().any(|known| host == *known || host.strip_suffix(known).is_some_and(|prefix| prefix.ends_with('.')))
}
