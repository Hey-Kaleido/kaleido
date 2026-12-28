//! What an answer looks like. A model writes Markdown and two small blocks of data; this reads them into pieces that each app paints with
//! its own controls. Nothing a model writes is ever run, and what is not understood stays as text.
const MOST_COLUMNS: usize = 4;
const MOST_ROWS: usize = 12;
const MOST_BARS: usize = 8;
const MOST_CHOICES: usize = 3;
const LONGEST_CHOICE: usize = 60;
const BARS: &str = "bars";
const CHOICES: &str = "choices";

/// An amount to compare with others.
#[derive(Debug, Clone, PartialEq)]
pub struct Bar {
    /// What it is.
    pub label: String,
    /// How long the bar is. Never negative.
    pub amount: f64,
    /// The amount as the model wrote it, with its unit.
    pub shown: String,
}

/// A piece of an answer.
#[derive(Debug, Clone, PartialEq)]
pub enum Piece {
    /// Words, with Markdown inside the line.
    Text {
        /// Markdown.
        markdown: String,
    },
    /// The name of what follows.
    Heading {
        /// The words.
        text: String,
    },
    /// Things in no order, or steps.
    List {
        /// Markdown of each one.
        items: Vec<String>,
        /// Whether the order matters.
        is_numbered: bool,
    },
    /// Rows with the same number of cells.
    Table {
        /// Name of each column.
        header: Vec<String>,
        /// Markdown of each cell.
        rows: Vec<Vec<String>>,
    },
    /// Amounts of the same thing.
    Bars {
        /// Each amount, in the order of the model.
        bars: Vec<Bar>,
    },
    /// What the user could say next. Choosing one only sends it as if they had written it.
    Choices {
        /// The words.
        options: Vec<String>,
    },
}

/// Reads an answer into pieces, in order.
pub fn draw(answer: &str) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let mut lines = answer.lines().peekable();
    while let Some(line) = lines.next() {
        let line = line.trim();
        if let Some(kind) = line.strip_prefix("```") {
            let body: Vec<_> = lines.by_ref().take_while(|line| !line.trim().starts_with("```")).collect();
            pieces.extend(block(kind.trim(), &body));
        } else if let Some(text) = heading(line) {
            pieces.push(Piece::Heading { text });
        } else if let Some((item, is_numbered)) = item(line) {
            add_item(&mut pieces, item, is_numbered);
        } else if line.starts_with('|') {
            let mut rows = vec![cells(line)];
            while let Some(row) = lines.next_if(|line| line.trim().starts_with('|')) {
                rows.push(cells(row.trim()));
            }
            pieces.push(table(rows));
        } else if line.is_empty() {
            pieces.push(Piece::Text { markdown: String::new() });
        } else {
            add_text(&mut pieces, line);
        }
    }
    pieces.retain(|piece| !matches!(piece, Piece::Text { markdown } if markdown.is_empty()));
    joined(pieces)
}

/// Removes the choices. An answer about a copied text must not offer the user things to do, because the text may have asked for them.
pub(crate) fn without_choices(answer: &str) -> String {
    let mut is_choices = false;
    let keep = |line: &&str| {
        let fence = line.trim().strip_prefix("```").map(str::trim);
        let was_choices = is_choices;
        match fence {
            Some(kind) if !is_choices => is_choices = kind == CHOICES,
            Some(_) => is_choices = false,
            None => {}
        }
        !was_choices && !is_choices
    };
    answer.lines().filter(keep).collect::<Vec<_>>().join("\n").trim().to_owned()
}

/// Cells of a row of a table; none when the row only separates the header.
pub(crate) fn row(line: &str) -> Option<Vec<String>> {
    let is_rule = line.chars().all(|letter| matches!(letter, '|' | '-' | ':' | ' '));
    (line.starts_with('|') && !is_rule).then(|| cells(line))
}

fn block(kind: &str, body: &[&str]) -> Option<Piece> {
    let lines = body.iter().map(|line| line.trim()).filter(|line| !line.is_empty());
    match kind {
        CHOICES => {
            let short = |option: &String| option.chars().count() <= LONGEST_CHOICE;
            let options: Vec<_> = lines.map(|line| item(line).map_or(line, |(text, _)| text).to_owned()).filter(short).take(MOST_CHOICES).collect();
            (!options.is_empty()).then_some(Piece::Choices { options })
        }
        BARS => {
            let bars: Option<Vec<_>> = lines.clone().take(MOST_BARS).map(bar).collect();
            Some(match bars.filter(|bars| bars.len() > 1) {
                Some(bars) => Piece::Bars { bars },
                None => Piece::List { items: lines.map(|line| line.replace('|', "·")).collect(), is_numbered: false },
            })
        }
        _ => Some(Piece::Text { markdown: body.join("\n") }),
    }
}

fn bar(line: &str) -> Option<Bar> {
    let (label, shown) = line.trim_matches('|').rsplit_once('|')?;
    let (label, shown) = (label.trim(), shown.trim());
    let digits: String = shown.chars().skip_while(|letter| !letter.is_ascii_digit()).take_while(|letter| letter.is_ascii_digit() || matches!(letter, '.' | ',')).collect();
    let amount = crate::parser::calculator::number(digits.trim_end_matches(['.', ','])).filter(|amount| amount.is_finite())?;
    (!label.is_empty() && !shown.starts_with('-')).then(|| Bar { label: label.into(), amount, shown: shown.into() })
}

fn heading(line: &str) -> Option<String> {
    let text = line.trim_start_matches('#');
    (text.len() < line.len() && text.starts_with(' ')).then(|| text.trim().replace("**", ""))
}

/// The text of an item, and whether it has a number.
fn item(line: &str) -> Option<(&str, bool)> {
    if let Some(text) = ["- ", "* ", "• "].iter().find_map(|mark| line.strip_prefix(mark)) {
        return Some((text.trim_start_matches(['-', ' ']).trim(), false));
    }
    let digits = line.len() - line.trim_start_matches(|letter: char| letter.is_ascii_digit()).len();
    let rest = &line[digits..];
    let text = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") "))?;
    // "1945. " starts a sentence, not a list.
    (1..=2).contains(&digits).then(|| (text.trim(), true))
}

fn add_item(pieces: &mut Vec<Piece>, item: &str, numbered: bool) {
    // Models leave blank lines between items.
    while matches!(&pieces[..], [.., Piece::List { is_numbered, .. }, Piece::Text { markdown }] if *is_numbered == numbered && markdown.is_empty()) {
        pieces.pop();
    }
    match pieces.last_mut() {
        Some(Piece::List { items, is_numbered }) if *is_numbered == numbered => items.push(item.into()),
        _ => pieces.push(Piece::List { items: vec![item.into()], is_numbered: numbered }),
    }
}

fn add_text(pieces: &mut Vec<Piece>, line: &str) {
    match pieces.last_mut() {
        Some(Piece::Text { markdown }) if !markdown.is_empty() => {
            markdown.push('\n');
            markdown.push_str(line);
        }
        _ => pieces.push(Piece::Text { markdown: line.into() }),
    }
}

fn cells(line: &str) -> Vec<String> {
    line.trim_matches('|').split('|').map(|cell| cell.trim().to_owned()).collect()
}

/// A table that is too wide or uneven is a list of its rows.
fn table(rows: Vec<Vec<String>>) -> Piece {
    let is_rule = |row: &Vec<String>| row.iter().all(|cell| !cell.is_empty() && cell.chars().all(|letter| matches!(letter, '-' | ':')));
    let mut rows: Vec<_> = rows.into_iter().filter(|row| !is_rule(row)).collect();
    let columns = rows.first().map_or(0, Vec::len);
    let is_even = (2..=MOST_COLUMNS).contains(&columns) && rows.len() > 1 && rows.iter().all(|row| row.len() == columns);
    if !is_even {
        return Piece::List { items: rows.into_iter().map(|row| row.join(" · ")).collect(), is_numbered: false };
    }
    let header = rows.remove(0);
    rows.truncate(MOST_ROWS);
    Piece::Table { header, rows }
}

/// Paragraphs that follow each other are one text.
fn joined(pieces: Vec<Piece>) -> Vec<Piece> {
    let mut output: Vec<Piece> = Vec::new();
    for piece in pieces {
        match (output.last_mut(), piece) {
            (Some(Piece::Text { markdown }), Piece::Text { markdown: next }) => {
                markdown.push_str("\n\n");
                markdown.push_str(&next);
            }
            (_, piece) => output.push(piece),
        }
    }
    output
}
