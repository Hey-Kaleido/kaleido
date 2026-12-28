use jiff::{Timestamp, ToSpan, ZonedDateTime, civil::Date};
use serde::{Deserialize, Serialize};

const KEEP_DAYS: i64 = 60;
const MOST_PER_DAY: usize = 24;
const BRIEF_HOURS: std::ops::Range<i8> = 5..20;

/// Something worthwhile the user got done. Never says what it was about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PieceKind {
    /// A focus session that reached its end.
    Focus,
    /// A completed reminder.
    Todo,
    /// Work an agent finished.
    Agent,
    /// A call joined from here.
    Meeting,
}

/// One piece and when it was earned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Piece {
    kind: PieceKind,
    at: Timestamp,
}

/// What one day of the week looks like.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayMosaic {
    /// Start of the day.
    pub starts_at: Timestamp,
    /// Pieces earned, oldest first.
    pub pieces: Vec<PieceKind>,
    /// True for the current day.
    pub is_today: bool,
    /// True for a day that has not come yet.
    pub is_ahead: bool,
}

/// Private record of what got done. A day without pieces is just empty: there are no streaks to lose.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Journal {
    pieces: Vec<Piece>,
    last_brief: Option<Date>,
}

impl Journal {
    /// Adds a piece. Returns false when the day is already full.
    pub fn record(&mut self, kind: PieceKind, now: &ZonedDateTime) -> bool {
        let oldest = now.timestamp().as_second() - KEEP_DAYS * 24 * 60 * 60;
        self.pieces.retain(|piece| piece.at.as_second() >= oldest);
        if self.on(now.date(), now).count() >= MOST_PER_DAY {
            return false;
        }
        self.pieces.push(Piece { kind, at: now.timestamp() });
        true
    }

    /// Takes back today's latest piece of a kind.
    pub fn undo(&mut self, kind: PieceKind, now: &ZonedDateTime) {
        let today = now.date();
        let found = self.pieces.iter().rposition(|piece| piece.kind == kind && day_of(piece, now) == today);
        if let Some(index) = found {
            self.pieces.remove(index);
        }
    }

    /// The current week, Monday first.
    pub fn week(&self, now: &ZonedDateTime) -> Vec<DayMosaic> {
        let today = now.date();
        let back = i64::from(today.weekday().to_monday_zero_offset());
        (0..7)
            .filter_map(|index| {
                let day = today.checked_add((index - back).days()).ok()?;
                Some(DayMosaic {
                    starts_at: day.to_zoned_datetime(now.time_zone().clone()).ok()?.timestamp(),
                    pieces: self.on(day, now).map(|piece| piece.kind).collect(),
                    is_today: day == today,
                    is_ahead: day > today,
                })
            })
            .collect()
    }

    /// True once a day, the first time the user shows up.
    pub fn take_brief(&mut self, now: &ZonedDateTime) -> bool {
        let is_due = BRIEF_HOURS.contains(&now.hour()) && self.last_brief != Some(now.date());
        if is_due {
            self.last_brief = Some(now.date());
        }
        is_due
    }

    fn on(&self, day: Date, now: &ZonedDateTime) -> impl Iterator<Item = &Piece> {
        self.pieces.iter().filter(move |piece| day_of(piece, now) == day)
    }
}

fn day_of(piece: &Piece, now: &ZonedDateTime) -> Date {
    piece.at.to_zoned_datetime(now.time_zone().clone()).date()
}
