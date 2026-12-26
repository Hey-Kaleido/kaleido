//! Spanish grammar.
use super::{ClockTime, DayPart, POMODORO_MINUTES, Slots, Token, awake_span_from, contains_phrase, count_words, drop_words, event_from, next_date, reminder_from, split_meridiem, title_from, tokenize};
use crate::{AwakeSpan, Command, MusicAction};
use jiff::{ToSpan, ZonedDateTime, civil::Weekday};

/// How much the sentence looks Spanish.
pub(super) fn score(input: &str) -> usize {
    const COMMON: &[&str] = &[
        "el", "la", "las", "los", "de", "con", "un", "una", "por", "para", "mi", "que", "hoy", "manana", "pon", "ponme", "en", "al", "hasta",
        "recuerdame", "agenda", "cancela", "minutos", "horas", "hora", "y",
    ];
    count_words(input, COMMON)
}

const TRAILING: &[&str] = &["y", "a", "de", "el", "la", "para", "que", "por", "favor"];

/// Turns a Spanish sentence into a command.
pub(super) fn interpret(input: &str, now: &ZonedDateTime) -> Command {
    let mut tokens = tokenize(input);
    let text = tokens.iter().map(|t| t.norm.as_str()).collect::<Vec<_>>().join(" ");
    let has = |phrases: &[&str]| phrases.iter().any(|p| contains_phrase(&text, p));

    let reminder = has(&["recuerdame", "recordarme", "acuerdame", "avisame", "recordatorio", "hazme acordar"]);
    let scheduling = has(&["agenda", "agendar", "agendame", "programa", "crea", "crear", "pon", "ponme", "anade", "agrega"]);
    let event_noun = has(&["junta", "reunion", "cita", "evento", "llamada", "comida", "cena"]);

    if !reminder {
        if has(&["que tengo", "que hay hoy", "mi dia", "mi agenda", "mis pendientes", "mis juntas", "agenda de hoy"]) {
            return Command::ShowDay;
        }
        if has(&["temporizador", "timer", "pomodoro", "cronometro"]) {
            return timer(&mut tokens, now, has(&["cancela", "quita", "deten", "para", "apaga"]));
        }
        if !event_noun {
            if has(&["deja dormir", "puedes dormir", "ya duermete", "duermete", "deja de estar despierta"])
                && !has(&["no te duermas", "no dejes dormir", "no duermas", "no la dejes dormir"])
            {
                return Command::StopAwake;
            }
            if has(&["despierta", "despierto", "no te duermas", "no duermas", "no dejes dormir", "desvelate"]) {
                return Command::StartAwake { span: awake_span(&mut tokens, now) };
            }
            if let Some(action) = music_action(&text) {
                return Command::Music { action };
            }
        }
    }
    if reminder {
        return build_reminder(tokens, now);
    }
    if scheduling {
        return build_event(tokens, now);
    }
    Command::Unknown
}

fn timer(tokens: &mut Vec<Token>, now: &ZonedDateTime, cancel: bool) -> Command {
    // "de 10 minutos" and "por 10 minutos" mean the same here.
    let amount = (0..tokens.len()).find_map(|i| {
        let words: Vec<&str> = tokens[i..].iter().map(|t| t.norm.as_str()).collect();
        read_quantity(&words).map(|(minutes, _)| minutes)
    });
    match amount.or_else(|| extract(tokens, now).duration) {
        Some(minutes) => Command::StartTimer { minutes: minutes.clamp(1, 24 * 60) as u32 },
        None if cancel => Command::StopTimer,
        None => Command::StartTimer { minutes: POMODORO_MINUTES as u32 },
    }
}

fn music_action(text: &str) -> Option<MusicAction> {
    let has = |phrases: &[&str]| phrases.iter().any(|p| contains_phrase(text, p));
    if has(&["pausa", "pausar", "para la musica", "deten la musica", "quita la musica"]) {
        Some(MusicAction::Pause)
    } else if has(&["siguiente cancion", "siguiente rola", "cambia la cancion", "cambiale", "siguiente"]) {
        Some(MusicAction::Next)
    } else if has(&["cancion anterior", "rola anterior", "regresa la cancion", "anterior"]) {
        Some(MusicAction::Previous)
    } else if has(&["pon musica", "pon la musica", "reproduce", "dale play", "play", "continua la musica"]) {
        Some(MusicAction::Play)
    } else {
        None
    }
}

fn awake_span(tokens: &mut Vec<Token>, now: &ZonedDateTime) -> AwakeSpan {
    let until = tokens.iter().any(|t| t.norm == "hasta");
    awake_span_from(&extract(tokens, now), until, now)
}

fn build_reminder(mut tokens: Vec<Token>, now: &ZonedDateTime) -> Command {
    let slots = extract(&mut tokens, now);
    drop_words(&mut tokens, &["recuerdame", "recordarme", "acuerdame", "avisame", "recordatorio", "hazme", "acordar"]);
    let title = title_from(tokens, &["crea", "crear", "pon", "ponme", "un", "que", "de", "para", "por", "favor", "agrega", "anade"], TRAILING);
    reminder_from(title, &slots, now)
}

fn build_event(mut tokens: Vec<Token>, now: &ZonedDateTime) -> Command {
    let slots = extract(&mut tokens, now);
    let title = title_from(
        tokens,
        &["agenda", "agendar", "agendame", "programa", "crea", "crear", "pon", "ponme", "anade", "agrega", "un", "una", "por", "favor", "evento", "de", "para"],
        TRAILING,
    );
    event_from(title, &slots, now)
}

fn extract(tokens: &mut Vec<Token>, now: &ZonedDateTime) -> Slots {
    let mut slots = Slots::default();
    let mut i = 0;
    while i < tokens.len() {
        let norms: Vec<&str> = tokens[i..].iter().map(|t| t.norm.as_str()).collect();
        let used = match_offset(&norms, &mut slots)
            .or_else(|| match_duration(&norms, &mut slots))
            .or_else(|| match_part(&norms, &mut slots))
            .or_else(|| match_time(&norms, &mut slots))
            .or_else(|| match_day(&norms, &mut slots, now));
        match used {
            Some(count) => drop(tokens.drain(i..i + count)),
            None => i += 1,
        }
    }
    slots
}

/// Reads "media hora", "2 horas y media", "20 minutos". Returns minutes and tokens used.
fn read_quantity(words: &[&str]) -> Option<(i64, usize)> {
    match words {
        ["media", "hora", ..] => return Some((30, 2)),
        ["un", "cuarto", "de", "hora", ..] => return Some((15, 4)),
        _ => {}
    }
    let amount = number(words.first()?)?;
    let (unit, mut used) = (*words.get(1)?, 2);
    let mut minutes = match unit {
        "minuto" | "minutos" | "min" => amount,
        "hora" | "horas" | "h" => amount * 60,
        _ => return None,
    };
    if unit.starts_with('h') && words.get(2) == Some(&"y") {
        match words.get(3) {
            Some(&"media") => (minutes, used) = (minutes + 30, 4),
            Some(&"cuarto") => (minutes, used) = (minutes + 15, 4),
            _ => {}
        }
    }
    Some((minutes, used))
}

fn match_offset(words: &[&str], slots: &mut Slots) -> Option<usize> {
    let skip = match words {
        ["en", ..] => 1,
        ["dentro", "de", ..] => 2,
        _ => return None,
    };
    let rest = &words[skip..];
    if let Some((minutes, used)) = read_quantity(rest) {
        slots.offset_minutes = Some(minutes);
        return Some(skip + used);
    }
    let amount = number(rest.first()?)?;
    let days = match *rest.get(1)? {
        "dia" | "dias" => amount,
        "semana" | "semanas" => amount * 7,
        _ => return None,
    };
    slots.offset_minutes = Some(days * 24 * 60);
    Some(skip + 2)
}

fn match_duration(words: &[&str], slots: &mut Slots) -> Option<usize> {
    if !matches!(words.first(), Some(&"por" | &"durante")) {
        return None;
    }
    let (minutes, used) = read_quantity(&words[1..])?;
    slots.duration = Some(minutes);
    Some(1 + used)
}

fn match_part(words: &[&str], slots: &mut Slots) -> Option<usize> {
    let part = |word: &str| match word {
        "manana" | "madrugada" => Some(DayPart::Morning),
        "tarde" => Some(DayPart::Afternoon),
        "noche" => Some(DayPart::Night),
        _ => None,
    };
    let (found, used) = match words {
        ["por" | "en" | "de", "la", word, ..] => (part(word)?, 3),
        ["esta", word @ ("tarde" | "noche"), ..] => (part(word)?, 2),
        _ => return None,
    };
    slots.part = Some(found);
    Some(used)
}

fn match_time(words: &[&str], slots: &mut Slots) -> Option<usize> {
    let skip = usize::from(words.first() == Some(&"hasta"));
    let rest = &words[skip..];
    match rest {
        ["al" | "el", "mediodia", ..] => {
            slots.time = Some(ClockTime { hour: 12, minute: 0, exact: true });
            return Some(skip + 2);
        }
        ["a", "medianoche", ..] => {
            slots.time = Some(ClockTime { hour: 23, minute: 59, exact: true });
            return Some(skip + 2);
        }
        _ => {}
    }
    let lead = match rest {
        ["a", "la" | "las", ..] => 2,
        ["la" | "las", ..] if skip == 1 => 1,
        _ => return None,
    };
    let mut used = lead + 1;
    let word = *rest.get(lead)?;
    let (digits, suffix) = split_meridiem(word);
    let (mut hour, mut minute) = match digits.split_once(':') {
        Some((h, m)) => (h.parse::<i64>().ok()?, m.parse::<i64>().ok()?),
        None => (number(digits)?, 0),
    };
    if !(0..=23).contains(&hour) || !(0..=59).contains(&minute) {
        return None;
    }
    match &rest[used..] {
        ["y", "media", ..] => (minute, used) = (30, used + 2),
        ["y", "cuarto", ..] => (minute, used) = (15, used + 2),
        ["menos", "cuarto", ..] => (hour, minute, used) = ((hour + 23) % 24, 45, used + 2),
        ["y", n, ..] if number(n).is_some_and(|m| (1..60).contains(&m)) => (minute, used) = (number(n)?, used + 2),
        _ => {}
    }
    if rest.get(used..used + 2) == Some(&["en", "punto"]) {
        used += 2;
    }
    let mut meridiem = suffix;
    if meridiem.is_none() {
        meridiem = match rest.get(used) {
            Some(&"am") => Some(false),
            Some(&"pm") => Some(true),
            _ => None,
        };
        used += usize::from(meridiem.is_some());
    }
    let exact = meridiem.is_some() || hour > 12 || hour == 0;
    match meridiem {
        Some(true) if hour < 12 => hour += 12,
        Some(false) if hour == 12 => hour = 0,
        _ => {}
    }
    slots.time = Some(ClockTime { hour: hour as i8, minute: minute as i8, exact });
    Some(skip + used)
}

fn match_day(words: &[&str], slots: &mut Slots, now: &ZonedDateTime) -> Option<usize> {
    let today = now.date();
    let (day, used) = match words {
        ["pasado", "manana", ..] => (today.checked_add(2.days()).ok()?, 2),
        ["hoy", ..] => (today, 1),
        ["manana", ..] => (today.tomorrow().ok()?, 1),
        ["el" | "este" | "proximo", rest @ ..] => {
            let extra = usize::from(rest.first() == Some(&"proximo"));
            let rest = &rest[extra..];
            if let Some(target) = rest.first().and_then(|w| weekday(w)) {
                (today.nth_weekday(1, target).ok()?, 2 + extra)
            } else {
                let dia = usize::from(rest.first() == Some(&"dia"));
                let number = number(rest.get(dia)?)?;
                let month = match rest.get(dia + 1..dia + 3) {
                    Some(["de", name]) => month(name),
                    _ => None,
                };
                if month.is_none() && dia == 0 {
                    return None;
                }
                (next_date(today, number as i8, month)?, 1 + extra + dia + 1 + if month.is_some() { 2 } else { 0 })
            }
        }
        _ => return None,
    };
    slots.day = Some(day);
    Some(used)
}

fn number(word: &str) -> Option<i64> {
    const WORDS: [&str; 21] = [
        "cero", "uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve", "diez", "once", "doce", "trece",
        "catorce", "quince", "dieciseis", "diecisiete", "dieciocho", "diecinueve", "veinte",
    ];
    match word {
        "un" | "una" | "primero" => Some(1),
        "veinticinco" => Some(25),
        "treinta" => Some(30),
        "cuarenta" => Some(40),
        "cuarentaicinco" => Some(45),
        "cincuenta" => Some(50),
        _ => WORDS.iter().position(|w| *w == word).map(|n| n as i64).or_else(|| word.parse().ok().filter(|n| (0..=10_000).contains(n))),
    }
}

fn weekday(word: &str) -> Option<Weekday> {
    Some(match word {
        "lunes" => Weekday::Monday,
        "martes" => Weekday::Tuesday,
        "miercoles" => Weekday::Wednesday,
        "jueves" => Weekday::Thursday,
        "viernes" => Weekday::Friday,
        "sabado" => Weekday::Saturday,
        "domingo" => Weekday::Sunday,
        _ => return None,
    })
}

fn month(word: &str) -> Option<i8> {
    ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"]
        .iter()
        .position(|m| *m == word)
        .map(|m| m as i8 + 1)
}
