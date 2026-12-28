//! Arithmetic and unit conversion, without a network.
use super::{fold, lexicon::{Phrases, Units, lexicon}};
use std::{cmp::Reverse, sync::LazyLock};

#[derive(Clone, Copy, PartialEq)]
enum Measure {
    Length,
    Mass,
    Volume,
    Heat,
}

struct Unit {
    /// Written after the result, and understood in every language.
    symbol: &'static str,
    kind: Measure,
    size: f64,
    shift: f64,
    names: fn(&Units) -> &Phrases,
}

const fn unit(symbol: &'static str, kind: Measure, size: f64, names: fn(&Units) -> &Phrases) -> Unit {
    Unit { symbol, kind, size, shift: 0.0, names }
}

const UNITS: &[Unit] = &[
    unit("km", Measure::Length, 1000.0, |names| &names.km),
    unit("m", Measure::Length, 1.0, |names| &names.m),
    unit("cm", Measure::Length, 0.01, |names| &names.cm),
    unit("mm", Measure::Length, 0.001, |names| &names.mm),
    unit("mi", Measure::Length, 1609.344, |names| &names.mi),
    unit("yd", Measure::Length, 0.9144, |names| &names.yd),
    unit("ft", Measure::Length, 0.3048, |names| &names.ft),
    unit("in", Measure::Length, 0.0254, |names| &names.r#in),
    unit("kg", Measure::Mass, 1000.0, |names| &names.kg),
    unit("g", Measure::Mass, 1.0, |names| &names.g),
    unit("lb", Measure::Mass, 453.59237, |names| &names.lb),
    unit("oz", Measure::Mass, 28.349523125, |names| &names.oz),
    unit("L", Measure::Volume, 1.0, |names| &names.l),
    unit("ml", Measure::Volume, 0.001, |names| &names.ml),
    unit("gal", Measure::Volume, 3.785411784, |names| &names.gal),
    unit("°C", Measure::Heat, 1.0, |names| &names.celsius),
    Unit { symbol: "°F", kind: Measure::Heat, size: 5.0 / 9.0, shift: 32.0, names: |names| &names.fahrenheit },
];

impl Unit {
    fn is(&self, name: &str) -> bool {
        let symbol = self.symbol.to_lowercase();
        name == symbol || name == symbol.trim_start_matches('°') || (name == "lbs" && symbol == "lb") || (self.names)(&lexicon().units).has(name)
    }
}

/// Words for each sign, longest first so that "divided by" wins over "by".
static SIGNS: LazyLock<Vec<(String, &str)>> = LazyLock::new(|| {
    let math = &lexicon().math;
    let all = [(&math.percent_of, " % * "), (&math.divided, " / "), (&math.times, " * "), (&math.plus, " + "), (&math.minus, " - ")];
    let mut signs: Vec<_> = all.into_iter().flat_map(|(words, sign)| words.iter().map(move |word| (format!(" {word} "), sign))).collect();
    signs.push((" x ".into(), " * "));
    signs.sort_by_key(|(word, _)| Reverse(word.len()));
    signs
});

/// Solves the whole sentence, or returns none if any part of it is not a calculation.
pub(crate) fn answer(input: &str) -> Option<String> {
    let folded = input.split_whitespace().map(fold).collect::<Vec<_>>().join(" ");
    let mut text = folded.trim_matches(|c: char| c.is_whitespace() || "¿?=¡!.".contains(c));
    for phrase in lexicon().math.ask.iter() {
        text = text.strip_prefix(phrase).map_or(text, |rest| rest.trim_start_matches([' ', ':']));
    }
    if !text.contains(|c: char| c.is_ascii_digit()) {
        return None;
    }
    if let Some(result) = convert(text) {
        return Some(result);
    }
    let mut formula = format!(" {} ", text.replace('%', " % "));
    formula = formula.split_whitespace().collect::<Vec<_>>().join(" ");
    formula = format!(" {formula} ");
    for (word, sign) in SIGNS.iter() {
        formula = formula.replace(word, sign);
    }
    let compact: Vec<char> = formula.chars().map(|c| match c { '×' => '*', '÷' => '/', '−' => '-', c => c }).filter(|c| !c.is_whitespace()).collect();
    // A lone number is not a question, and dates or phone numbers are not subtractions.
    let has_sign = compact.iter().skip(1).any(|c| "+*/^%".contains(*c)) || formula.contains(" - ");
    if !has_sign {
        return None;
    }
    let mut solver = Solver { text: &compact, at: 0 };
    let value = solver.sum()?;
    (solver.at == compact.len() && value.is_finite()).then(|| show(value))
}

fn convert(text: &str) -> Option<String> {
    let math = &lexicon().math;
    let split = text.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ',' | '-')))?;
    let value = number(&text[..split])?;
    let words: Vec<&str> = text[split..].split_whitespace().filter(|word| !math.degrees.has(word)).collect();
    let [from, link, to] = words[..] else { return None };
    if !math.to.has(link) {
        return None;
    }
    let named = |name: &str| UNITS.iter().find(|unit| unit.is(name));
    let (from, to) = (named(from)?, named(to)?);
    (from.kind == to.kind).then(|| format!("{} {}", show((value - from.shift) * from.size / to.size + to.shift), to.symbol))
}

/// A comma before exactly three digits groups thousands; otherwise it marks decimals.
pub(crate) fn number(text: &str) -> Option<f64> {
    let groups = text.split(',').skip(1).all(|part| part.split('.').next().is_some_and(|digits| digits.len() == 3));
    text.replace(',', if groups { "" } else { "." }).parse().ok()
}

fn show(value: f64) -> String {
    let text = format!("{value:.6}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0".into() } else { text.into() }
}

struct Solver<'a> {
    text: &'a [char],
    at: usize,
}

impl Solver<'_> {
    fn take(&mut self, sign: char) -> bool {
        let found = self.text.get(self.at) == Some(&sign);
        self.at += usize::from(found);
        found
    }

    fn sum(&mut self) -> Option<f64> {
        let mut total = self.product()?;
        loop {
            let direction = if self.take('+') { 1.0 } else if self.take('-') { -1.0 } else { return Some(total) };
            let start = self.at;
            let value = self.product()?;
            // "200 + 10%" adds a tenth of 200.
            let is_share = self.text[self.at - 1] == '%' && !self.text[start..self.at].iter().any(|c| "*/".contains(*c));
            total += direction * if is_share { total * value } else { value };
        }
    }

    fn product(&mut self) -> Option<f64> {
        let mut total = self.power()?;
        loop {
            if self.take('*') {
                total *= self.power()?;
            } else if self.take('/') {
                total /= self.power()?;
            } else {
                return Some(total);
            }
        }
    }

    fn power(&mut self) -> Option<f64> {
        if self.take('-') {
            return self.power().map(|value| -value);
        }
        let mut value = self.atom()?;
        if self.take('%') {
            value /= 100.0;
        }
        if self.take('^') { Some(value.powf(self.power()?)) } else { Some(value) }
    }

    fn atom(&mut self) -> Option<f64> {
        if self.take('(') {
            let value = self.sum()?;
            return self.take(')').then_some(value);
        }
        let start = self.at;
        while self.text.get(self.at).is_some_and(|c| c.is_ascii_digit() || matches!(c, '.' | ',')) {
            self.at += 1;
        }
        number(&self.text[start..self.at].iter().collect::<String>())
    }
}
