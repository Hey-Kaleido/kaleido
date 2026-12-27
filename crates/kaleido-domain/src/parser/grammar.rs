//! One grammar for every language: reminders, events, timers, music and the words for time.
use super::lexicon::{Grammar, Music, Phrases, lexicon};
use super::{
    ClockTime, DayPart, POMODORO_MINUTES, Slots, Token, awake_span_from, contains_phrase, count_words, event_from, next_date, reminder_from, split_meridiem, title_from,
    tokenize, written,
};
use crate::{Command, MusicAction, MusicService, Repeat};
use jiff::{ToSpan, ZonedDateTime, civil::{Date, Weekday}};

const DAY: i64 = 24 * 60;

impl Grammar {
    /// How much the sentence looks like this language.
    pub(super) fn score(&self, input: &str) -> usize {
        count_words(input, &self.common)
    }

    /// Turns a sentence into a command.
    pub(super) fn interpret(&self, input: &str, now: &ZonedDateTime) -> Command {
        let mut tokens = tokenize(input);
        let text = norms(&tokens).join(" ");
        if let Some(command) = self.named_music(&tokens, &text) {
            return command;
        }
        if self.reminder.ask.within(&text) {
            let slots = self.extract(&mut tokens, now);
            drop_phrases(&mut tokens, &self.reminder.ask);
            return reminder_from(title_from(tokens, &self.reminder.leading, &self.trailing), &slots, now);
        }
        if self.show_day.within(&text) {
            return Command::ShowDay;
        }
        if self.timer.nouns.within(&text) {
            let amount = (0..tokens.len()).find_map(|start| self.length(&norms(&tokens[start..])));
            return match amount {
                Some((minutes, _)) => Command::StartTimer { minutes: minutes.clamp(1, DAY) as u32 },
                None if self.timer.cancel.within(&text) => Command::StopTimer,
                None => Command::StartTimer { minutes: POMODORO_MINUTES as u32 },
            };
        }
        if !self.event.nouns.within(&text) {
            // "Stop staying awake" also says "awake", so the longest phrase decides.
            let (start, stop) = (self.awake.start.longest_within(&text), self.awake.stop.longest_within(&text));
            if stop > start {
                return Command::StopAwake;
            }
            if start > 0 {
                let until = self.awake.until.within(&text);
                return Command::StartAwake { span: awake_span_from(&self.extract(&mut tokens, now), until, now) };
            }
            if self.music.name_song.within(&text) {
                return Command::NameSong;
            }
            if let Some(action) = self.music_action(&text) {
                return Command::Music { action, service: service_in(&text) };
            }
        }
        if self.event.ask.within(&text) {
            let slots = self.extract(&mut tokens, now);
            return event_from(title_from(tokens, &self.event.leading, &self.trailing), &slots, now);
        }
        Command::Unknown
    }

    /// Reads "play Paper Boats on Spotify". Without a name it is about what already plays.
    fn named_music(&self, tokens: &[Token], text: &str) -> Option<Command> {
        // "Play" belongs to several languages, so what is not a name is checked in all of them.
        let in_any = |test: &dyn Fn(&Music) -> bool| lexicon().grammars.iter().any(|grammar| test(&grammar.music));
        if in_any(&|music| music.next.within(text) || music.previous.within(text)) {
            return None;
        }
        let words = norms(tokens);
        let start = self.music.named.start(&words)?;
        let (service, count) = match words[start..] {
            [.., "spotify"] => (Some(MusicService::Spotify), 1),
            [.., "apple", "music"] => (Some(MusicService::AppleMusic), 2),
            _ => (None, 0),
        };
        // The word before the app only joins it to the name.
        let end = if count == 0 { words.len() } else { words.len() - count - 1 };
        let name = tokens.get(start..end).filter(|name| !name.is_empty())?;
        let plain = norms(name).join(" ");
        let is_plain = in_any(&|music| music.anything.has(&plain));
        (!is_plain).then(|| Command::PlayMusic { query: written(name), service })
    }

    fn music_action(&self, text: &str) -> Option<MusicAction> {
        let music = &self.music;
        if music.play_alone.has(text) {
            return Some(MusicAction::Play);
        }
        let options = [
            (&music.in_order, MusicAction::InOrder), (&music.play_once, MusicAction::PlayOnce), (&music.shuffle, MusicAction::Shuffle),
            (&music.repeat, MusicAction::Repeat), (&music.favorite, MusicAction::Favorite), (&music.pause, MusicAction::Pause), (&music.next, MusicAction::Next), (&music.previous, MusicAction::Previous),
            (&music.play, MusicAction::Play),
        ];
        options.into_iter().find(|(phrases, _)| phrases.within(text)).map(|(_, action)| action)
    }

    /// Takes every mention of time out of the sentence.
    pub(super) fn extract(&self, tokens: &mut Vec<Token>, now: &ZonedDateTime) -> Slots {
        let mut slots = Slots::default();
        let mut at = 0;
        while at < tokens.len() {
            let words = norms(&tokens[at..]);
            let used = self
                .repeat(&words, &mut slots, now)
                .or_else(|| self.offset(&words, &mut slots))
                .or_else(|| self.duration(&words, &mut slots))
                .or_else(|| self.part(&words, &mut slots))
                .or_else(|| self.time(&words, &mut slots))
                .or_else(|| self.day(&words, &mut slots, now));
            match used {
                Some(count) => drop(tokens.drain(at..at + count)),
                None => at += 1,
            }
        }
        slots
    }

    /// Reads "every day", "every morning", "every Monday" or "on Mondays".
    fn repeat(&self, words: &[&str], slots: &mut Slots, now: &ZonedDateTime) -> Option<usize> {
        let said = &self.repeats;
        let spans = [
            (&said.daily, Repeat::Daily), (&said.weekdays, Repeat::Days { days: vec![1, 2, 3, 4, 5] }), (&said.weekly, Repeat::Weekly), (&said.monthly, Repeat::Monthly),
        ];
        let span = spans.into_iter().filter_map(|(phrases, repeats)| Some((repeats, phrases.start(words)?))).max_by_key(|(_, used)| *used);
        if let Some((repeats, used)) = span {
            slots.repeats = Some(repeats);
            return Some(used);
        }
        let parts = &said.parts;
        if let Some((part, used)) = longest([(&parts.morning, DayPart::Morning), (&parts.afternoon, DayPart::Afternoon), (&parts.night, DayPart::Night)], words) {
            (slots.repeats, slots.part) = (Some(Repeat::Daily), Some(part));
            return Some(used);
        }
        let named = |at: usize, names: &super::lexicon::Names<7>| names.start(&words[at..]).map(|(index, count)| (index, at + count));
        let any = |at: usize| named(at, &said.many).or_else(|| named(at, &self.days.weekdays));
        let every = said.every.start(words).and_then(any);
        let on = || named(said.on.start(words)?, &said.many).or_else(|| named(0, &said.many).filter(|_| said.on.has("")));
        let (index, mut used) = every.or_else(on)?;
        let mut days = vec![index as u8 + 1];
        // "Monday, Wednesday and every Friday"
        while let Some((index, end)) = {
            let link = used + said.and.start(&words[used..]).unwrap_or(0);
            let lead = said.every.start(&words[link..]).into_iter().chain(said.on.start(&words[link..])).max().unwrap_or(0);
            any(link + lead).or_else(|| any(link))
        } {
            days.push(index as u8 + 1);
            used = end;
        }
        days.sort_unstable();
        days.dedup();
        if let [_] = days[..] {
            let (target, today) = (Weekday::from_monday_zero_offset(index as i8).ok()?, now.date());
            // Today may be the first one; a gone hour is moved a week later.
            slots.day = Some(if today.weekday() == target { today } else { today.nth_weekday(1, target).ok()? });
            slots.repeats = Some(Repeat::Weekly);
        } else {
            slots.repeats = Some(Repeat::Days { days });
        }
        Some(used + self.bare_part(&words[used..], slots))
    }

    /// Reads "half an hour", "2 hours and a half" or "20min". Returns minutes and words used.
    pub(super) fn length(&self, words: &[&str]) -> Option<(i64, usize)> {
        if let Some(whole) = self.lengths.whole.start(words) {
            return Some(whole);
        }
        let first = *words.first()?;
        let glued = first.find(|letter: char| !letter.is_ascii_digit()).filter(|at| *at > 0).map(|at| first.split_at(at));
        let (amount, unit, mut used) = match glued {
            Some((digits, unit)) => (digits.parse().ok().filter(|amount| *amount <= 10_000)?, unit, 1),
            None => {
                let (amount, used) = self.amount(words)?;
                (amount, *words.get(used)?, used + 1)
            }
        };
        if self.lengths.minute.has(unit) {
            return Some((amount, used));
        }
        if !self.lengths.hour.has(unit) {
            return None;
        }
        let (extra, more) = self.lengths.after_hours.start(&words[used..]).unwrap_or_default();
        used += more;
        Some((amount * 60 + extra, used))
    }

    /// A number, or the article of "an hour".
    fn amount(&self, words: &[&str]) -> Option<(i64, usize)> {
        self.numbers.one.start(words).map(|used| (1, used)).or_else(|| self.number(words))
    }

    fn offset(&self, words: &[&str], slots: &mut Slots) -> Option<usize> {
        let lead = self.lengths.from_now.start(words)?;
        let rest = &words[lead..];
        if let Some((minutes, used)) = self.length(rest) {
            slots.offset_minutes = Some(minutes);
            return Some(lead + used);
        }
        let (amount, used) = self.amount(rest)?;
        let unit = *rest.get(used)?;
        let days = if self.lengths.day.has(unit) { amount } else { self.lengths.week.has(unit).then_some(amount * 7)? };
        slots.offset_minutes = Some(days * DAY);
        Some(lead + used + 1)
    }

    fn duration(&self, words: &[&str], slots: &mut Slots) -> Option<usize> {
        let lead = self.lengths.lasting.start(words)?;
        let (minutes, used) = self.length(&words[lead..])?;
        slots.duration = Some(minutes);
        Some(lead + used)
    }

    fn part(&self, words: &[&str], slots: &mut Slots) -> Option<usize> {
        let parts = &self.parts;
        let (part, used) = longest([(&parts.morning, DayPart::Morning), (&parts.afternoon, DayPart::Afternoon), (&parts.night, DayPart::Night)], words)?;
        slots.part = Some(part);
        Some(used)
    }

    fn time(&self, words: &[&str], slots: &mut Slots) -> Option<usize> {
        let clock = &self.clock;
        if let Some((minutes, used)) = clock.whole.start(words) {
            slots.time = Some(ClockTime { hour: (minutes / 60) as i8, minute: (minutes % 60) as i8, exact: true });
            return Some(used);
        }
        let strong = clock.lead.start(words).and_then(|lead| self.clock_time(&words[lead..], false).map(|(time, used)| (time, lead + used)));
        let (time, used) = strong.or_else(|| {
            let lead = clock.weak_lead.start(words)?;
            self.clock_time(&words[lead..], true).map(|(time, used)| (time, lead + used)).filter(|(_, used)| *used > lead)
        })?;
        slots.time = Some(time);
        Some(used)
    }

    /// Reads "4", "16:30", "16h30", "4 pm", "quarter to 5" or "cuatro y media". When `must_show`, a lone number is not enough.
    fn clock_time(&self, words: &[&str], must_show: bool) -> Option<(ClockTime, usize)> {
        let clock = &self.clock;
        let (mut shift, mut used) = clock.before.start(words).unwrap_or_default();
        let (digits, mut meridiem) = split_meridiem(words.get(used)?);
        let mut shows = shift != 0;
        let (mut hour, mut minute) = match digits.split_once([':', 'h']).filter(|(hour, _)| hour.parse::<i64>().is_ok()) {
            Some((hour, minute)) => {
                (shows, used) = (true, used + 1);
                (hour.parse().ok()?, if minute.is_empty() { 0 } else { minute.parse().ok()? })
            }
            None if meridiem.is_some() => {
                used += 1;
                (digits.parse().ok()?, 0)
            }
            None => {
                // Read alone first: in "las cuatro y veinte" the link joins minutes, not units.
                let hour = self.simple_number(words[used])?;
                used += 1;
                (hour, 0)
            }
        };
        if !(0..=23).contains(&hour) || !(0..=59).contains(&minute) {
            return None;
        }
        let said_hour = clock.hour_words.start(&words[used..]).filter(|count| *count > 0);
        used += said_hour.unwrap_or(0);
        // An hour word alone after a bare number may be a length: "2 heures".
        shows |= said_hour.is_some();
        if let Some((extra, count)) = clock.after.start(&words[used..]) {
            (shift, used) = (shift + extra, used + count);
        } else if minute == 0 {
            let link = clock.link.start(&words[used..]).or(said_hour.map(|_| 0));
            let said = link.and_then(|link| self.number(&words[used + link..]).map(|(number, count)| (number, link + count)));
            if let Some((number, count)) = said.filter(|(number, _)| (1..60).contains(number)) {
                (minute, used) = (number, used + count);
            }
        }
        used += clock.sharp.start(&words[used..]).unwrap_or(0);
        if meridiem.is_none() {
            meridiem = match words.get(used) {
                Some(&"am") => Some(false),
                Some(&"pm") => Some(true),
                _ => None,
            };
            used += usize::from(meridiem.is_some());
        }
        if must_show && !shows && meridiem.is_none() {
            return None;
        }
        let exact = meridiem.is_some() || hour > 12 || hour == 0;
        match meridiem {
            Some(true) if hour < 12 => hour += 12,
            Some(false) if hour == 12 => hour = 0,
            _ => {}
        }
        let total = (hour * 60 + minute + shift).rem_euclid(DAY);
        // A quarter to one is 12:45 on the dial, not 0:45.
        let hour = if !exact && total < 60 { 12 } else { total / 60 };
        Some((ClockTime { hour: hour as i8, minute: (total % 60) as i8, exact }, used))
    }

    fn day(&self, words: &[&str], slots: &mut Slots, now: &ZonedDateTime) -> Option<usize> {
        let (days, today) = (&self.days, now.date());
        let (day, used) = if let Some(used) = days.after_tomorrow.start(words) {
            (today.checked_add(2.days()).ok()?, used + self.bare_part(&words[used..], slots))
        } else if let Some(used) = days.today.start(words) {
            (today, used)
        } else if let Some(used) = days.tomorrow.start(words) {
            (today.tomorrow().ok()?, used + self.bare_part(&words[used..], slots))
        } else if let Some((day, used)) = self.weekday(words, today) {
            (day, used + self.bare_part(&words[used..], slots))
        } else {
            days.dates.iter().filter_map(|pattern| self.date(pattern, words, today)).max_by_key(|(_, used)| *used)?
        };
        slots.day = Some(day);
        Some(used)
    }

    /// Reads "morning" in "tomorrow morning". Returns its words.
    fn bare_part(&self, words: &[&str], slots: &mut Slots) -> usize {
        let bare = &self.parts.after_day;
        let part = longest([(&bare.morning, DayPart::Morning), (&bare.afternoon, DayPart::Afternoon), (&bare.night, DayPart::Night)], words);
        part.map_or(0, |(part, count)| {
            slots.part = Some(part);
            count
        })
    }

    fn weekday(&self, words: &[&str], today: Date) -> Option<(Date, usize)> {
        let days = &self.days;
        // The longest lead may be part of nothing: "" also starts every sentence.
        let leads = [days.lead.start(words)?, 0];
        let lead = leads.into_iter().find(|lead| (*lead > 0 || days.lead.has("")) && days.weekdays.start(&words[*lead..]).is_some())?;
        let (index, used) = days.weekdays.start(&words[lead..])?;
        let used = lead + used;
        let target = Weekday::from_monday_zero_offset(index as i8).ok()?;
        Some((today.nth_weekday(1, target).ok()?, used + days.after_weekday.start(&words[used..]).unwrap_or(0)))
    }

    /// Reads a date written like `pattern`, such as "{month} {day}".
    fn date(&self, pattern: &str, words: &[&str], today: Date) -> Option<(Date, usize)> {
        let (mut used, mut day, mut month) = (0, None, None);
        for piece in pattern.split(' ') {
            let rest = words.get(used..)?;
            used += match piece {
                "{day}" => {
                    let number = self.simple_number(self.numbers.ordinal_endings.strip(rest.first()?)).filter(|day| (1..=31).contains(day))?;
                    day = Some(number as i8);
                    1
                }
                "{month}" => {
                    let (index, count) = self.days.months.start(rest)?;
                    month = Some(index as i8 + 1);
                    count
                }
                word => (*rest.first()? == word).then_some(1)?,
            };
        }
        Some((next_date(today, day?, month)?, used))
    }

    /// Reads "5", "cinco" or "treinta y cinco". Returns the number and its words.
    fn number(&self, words: &[&str]) -> Option<(i64, usize)> {
        let first = self.simple_number(words.first()?)?;
        let is_said_tens = (20..=90).contains(&first) && first % 10 == 0 && self.numbers.words.get(words[0]).is_some();
        if is_said_tens && let Some(link) = self.numbers.link.start(&words[1..]) {
            let units = words.get(1 + link).and_then(|word| self.numbers.words.get(word)).filter(|units| (1..10).contains(units));
            if let Some(units) = units {
                return Some((first + units, link + 2));
            }
        }
        Some((first, 1))
    }

    fn simple_number(&self, word: &str) -> Option<i64> {
        self.numbers.words.get(word).or_else(|| word.parse().ok().filter(|number| (0..=10_000).contains(number)))
    }
}

/// The option with the longest phrase that starts the sentence.
fn longest(options: [(&Phrases, DayPart); 3], words: &[&str]) -> Option<(DayPart, usize)> {
    options.into_iter().filter_map(|(phrases, part)| Some((part, phrases.start(words)?))).max_by_key(|(_, used)| *used)
}

pub(super) fn service_in(text: &str) -> Option<MusicService> {
    let services = [("spotify", MusicService::Spotify), ("apple music", MusicService::AppleMusic)];
    services.into_iter().find(|(name, _)| contains_phrase(text, name)).map(|(_, service)| service)
}

fn norms(tokens: &[Token]) -> Vec<&str> {
    tokens.iter().map(|token| token.norm.as_str()).collect()
}

fn drop_phrases(tokens: &mut Vec<Token>, phrases: &Phrases) {
    let mut at = 0;
    while at < tokens.len() {
        match phrases.start(&norms(&tokens[at..])) {
            Some(count) if count > 0 => drop(tokens.drain(at..at + count)),
            _ => at += 1,
        }
    }
}
