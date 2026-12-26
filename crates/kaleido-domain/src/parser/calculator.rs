//! Arithmetic and unit conversion, without a network.
use super::fold;

const ASKING: &[&str] = &["cuanto es", "cuanto son", "calcula", "convierte", "what is", "whats", "how much is", "calculate", "convert"];
const WORDS: &[(&str, &str)] = &[
    (" dividido entre ", " / "), (" dividido por ", " / "), (" divided by ", " / "), (" multiplicado por ", " * "), (" % de ", " % * "),
    (" % of ", " % * "), (" por ciento de ", " % * "), (" percent of ", " % * "), (" por ", " * "), (" times ", " * "), (" x ", " * "),
    (" entre ", " / "), (" mas ", " + "), (" plus ", " + "), (" menos ", " - "), (" minus ", " - "),
];

#[derive(Clone, Copy, PartialEq)]
enum Measure {
    Length,
    Mass,
    Volume,
    Heat,
}

/// Names, kind, size in the base unit, and shift for temperatures. The first name is the one shown.
const UNITS: &[(&[&str], Measure, f64, f64)] = &[
    (&["km", "kilometro", "kilometros", "kilometer", "kilometers"], Measure::Length, 1000.0, 0.0),
    (&["m", "metro", "metros", "meter", "meters"], Measure::Length, 1.0, 0.0),
    (&["cm", "centimetro", "centimetros", "centimeter", "centimeters"], Measure::Length, 0.01, 0.0),
    (&["mm", "milimetro", "milimetros", "millimeter", "millimeters"], Measure::Length, 0.001, 0.0),
    (&["mi", "milla", "millas", "mile", "miles"], Measure::Length, 1609.344, 0.0),
    (&["yd", "yarda", "yardas", "yard", "yards"], Measure::Length, 0.9144, 0.0),
    (&["ft", "pie", "pies", "foot", "feet"], Measure::Length, 0.3048, 0.0),
    (&["in", "pulgada", "pulgadas", "inch", "inches"], Measure::Length, 0.0254, 0.0),
    (&["kg", "kilo", "kilos", "kilogramo", "kilogramos", "kilogram", "kilograms"], Measure::Mass, 1000.0, 0.0),
    (&["g", "gramo", "gramos", "gram", "grams"], Measure::Mass, 1.0, 0.0),
    (&["lb", "lbs", "libra", "libras", "pound", "pounds"], Measure::Mass, 453.59237, 0.0),
    (&["oz", "onza", "onzas", "ounce", "ounces"], Measure::Mass, 28.349523125, 0.0),
    (&["L", "l", "litro", "litros", "liter", "liters"], Measure::Volume, 1.0, 0.0),
    (&["ml", "mililitro", "mililitros", "milliliter", "milliliters"], Measure::Volume, 0.001, 0.0),
    (&["gal", "galon", "galones", "gallon", "gallons"], Measure::Volume, 3.785411784, 0.0),
    (&["°C", "c", "°c", "celsius", "centigrados"], Measure::Heat, 1.0, 0.0),
    (&["°F", "f", "°f", "fahrenheit"], Measure::Heat, 5.0 / 9.0, 32.0),
];

/// Solves the whole sentence, or returns none if any part of it is not a calculation.
pub(super) fn answer(input: &str) -> Option<String> {
    let folded = input.split_whitespace().map(fold).collect::<Vec<_>>().join(" ");
    let mut text = folded.trim_matches(|c: char| c.is_whitespace() || "¿?=¡!.".contains(c));
    for phrase in ASKING {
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
    for (word, sign) in WORDS {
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
    let split = text.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ',' | '-')))?;
    let value = number(&text[..split])?;
    let words: Vec<&str> = text[split..].split_whitespace().filter(|word| !matches!(*word, "grados" | "degrees")).collect();
    let [from, "a" | "en" | "to" | "in", to] = words[..] else { return None };
    let unit = |name: &str| UNITS.iter().find(|unit| unit.0.contains(&name));
    let ((_, kind, size, shift), (names, target, target_size, target_shift)) = (unit(from)?, unit(to)?);
    (kind == target).then(|| format!("{} {}", show((value - shift) * size / target_size + target_shift), names[0]))
}

/// A comma before exactly three digits groups thousands; otherwise it marks decimals.
fn number(text: &str) -> Option<f64> {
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
