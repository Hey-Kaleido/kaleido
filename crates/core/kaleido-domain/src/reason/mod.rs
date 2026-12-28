//! A model on this computer thinks first: it says which results the user expects and which tools give them, and then what each tool
//! needs. It only fills forms. Kaleido checks them against the catalog, asks for a yes when something is written, and does the rest.
mod moment;
mod quote;

use crate::{Command, AnswerShape, Step, catalog::{self, NONE, Param, ParamKind, Tool}, parser::steps::{MOST_STEPS, in_context}};
use jiff::ZonedDateTime;

const RULES: &str = include_str!("rules.txt");
/// Not tools: the user wants an answer, and the model says what it should look like.
const SHAPES: [(&str, AnswerShape, &str); 4] = [
    ("talk", AnswerShape::Words, "greet, chat, joke, explain, translate, advise, write a text, answer about the world"),
    ("show_steps", AnswerShape::Steps, "tell how to do something, step by step"),
    ("show_list", AnswerShape::List, "give several ideas, options or examples"),
    ("show_comparison", AnswerShape::Table, "put two or more things side by side"),
];

/// What an answer in a form may be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Accepts {
    /// Free words.
    Words,
    /// Exactly one of these.
    OneOf {
        /// What can be chosen.
        options: Vec<String>,
    },
}

/// One question of a form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    /// Its name.
    pub name: String,
    /// What to write in it.
    pub about: String,
    /// What it takes.
    pub accepts: Accepts,
}

/// Something for a model to fill in, field by field and in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Questionnaire {
    /// Who the model is and what it knows.
    pub instructions: String,
    /// What it is asked now.
    pub question: String,
    /// What it must write.
    pub fields: Vec<Field>,
    /// How many times it may fill them, once per thing the user wants.
    pub most: u32,
}

/// What to do with a request once it was thought over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Do this, in order.
    Act {
        /// Each command with the words that asked for it.
        steps: Vec<Step>,
    },
    /// The user wants words, or something Kaleido cannot do.
    Answer {
        /// What the answer should look like.
        shape: AnswerShape,
    },
}

/// First question: which results does the user expect, and which tool gives each one?
pub fn plan_form(request: &str) -> Questionnaire {
    let all = || SHAPES.iter().map(|(id, _, purpose)| (*id, *purpose)).chain(catalog::TOOLS.iter().map(|tool| (tool.id, tool.purpose)));
    let tools: Vec<_> = all().map(|(id, purpose)| format!("{id}: {purpose}")).collect();
    let options = all().map(|(id, _)| id.to_owned()).collect();
    Questionnaire {
        instructions: RULES.replace("{tools}", &tools.join("\n")),
        question: request.into(),
        fields: vec![
            Field { name: "result".into(), about: "What happens when this is done, in a few words".into(), accepts: Accepts::Words },
            Field { name: "tool".into(), about: "The one tool that makes it happen".into(), accepts: Accepts::OneOf { options } },
        ],
        most: MOST_STEPS as u32,
    }
}

/// One thing to do, as the model reasoned it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Intent {
    /// The result the user expects, in the model's words.
    pub result: String,
    /// What gives it.
    pub tool: &'static Tool,
}

/// The intents of a filled plan, in order. Empty when words are enough; none when the form was not filled as asked.
pub fn intents(plan: &[Vec<String>]) -> Option<Vec<Intent>> {
    let read = |row: &Vec<String>| match &row[..] {
        [result, id] => Some((result.clone(), id.clone())),
        _ => None,
    };
    let rows = plan.iter().map(read).collect::<Option<Vec<_>>>().filter(|rows| !rows.is_empty())?;
    rows.into_iter().filter(|(_, id)| shape_named(id).is_none()).map(|(result, id)| Some(Intent { result, tool: catalog::find(&id)? })).collect()
}

/// What the answer of a filled plan should look like.
pub fn shape(plan: &[Vec<String>]) -> AnswerShape {
    plan.iter().find_map(|row| shape_named(row.get(1)?)).unwrap_or_default()
}

fn shape_named(id: &str) -> Option<AnswerShape> {
    SHAPES.iter().find(|(name, ..)| *name == id).map(|(_, shape, _)| *shape)
}

/// Second question: what does the tool need? None when it needs nothing.
pub fn values_form(intent: &Intent, request: &str) -> Option<Questionnaire> {
    let fields: Vec<_> = intent.tool.params.iter().flat_map(fields).collect();
    // The result settles choices, but a small model would also copy texts and amounts from it.
    let only_chooses = intent.tool.params.iter().all(|param| matches!(param.kind, ParamKind::OneOf(_) | ParamKind::Percent));
    let result = if only_chooses { format!("\nExpected result: {}", intent.result) } else { String::new() };
    (!fields.is_empty()).then(|| Questionnaire {
        instructions: format!(
            "You fill in the values of an action from what the user said. Copy the user's own words, in their language, without translating. \
             Write {NONE} for everything the user did not say.",
        ),
        question: format!("The user said: \"{request}\"\nAction: {}{result}", intent.tool.id),
        fields,
        most: 1,
    })
}

fn fields(param: &Param) -> Vec<Field> {
    let field = |name: String, about: &str, accepts| Field { name, about: about.into(), accepts };
    let accepts = match param.kind {
        ParamKind::Moment => return moment::fields().into(),
        ParamKind::OneOf(options) => Accepts::OneOf { options: options.iter().map(|option| (*option).to_owned()).collect() },
        _ => Accepts::Words,
    };
    let value = field(param.name.into(), param.about, accepts);
    if needs_words(param.kind) {
        let words = field(format!("{}_words", param.name), "the exact words of the user that say it; none if there are no such words", Accepts::Words);
        return vec![words, value];
    }
    vec![value]
}

/// A small model fills every field, so an optional amount must come with the words that say it.
fn needs_words(kind: ParamKind) -> bool {
    matches!(kind, ParamKind::Minutes | ParamKind::Percent | ParamKind::Hour)
}

/// The command of a tool with the values the model read. None when they are not what the tool accepts.
pub fn command(tool: &Tool, answers: &[String], request: &str, now: &ZonedDateTime) -> Option<Command> {
    let mut answers = answers.iter().map(String::as_str);
    let mut has_length = false;
    let texts = tool.params.iter().map(|param| {
        if param.kind == ParamKind::Moment {
            let said: Vec<_> = answers.by_ref().take(moment::FIELDS).collect();
            return Some(moment::read(&said, request, now).unwrap_or_else(|| NONE.into()));
        }
        let words = if needs_words(param.kind) { answers.next().filter(|words| quote::quote(words, request).is_some()) } else { Some(request) };
        let read = answers.next()?;
        Some(match param.kind {
            _ if words.is_none() || quote::is_none(read) => NONE.into(),
            // The user's own spelling is better than a copy of it.
            ParamKind::Text | ParamKind::MaybeText => quote::quote(read, request).unwrap_or_else(|| read.to_owned()),
            ParamKind::Site if !quote::names_site(read, request) => NONE.into(),
            // "60 min" is sixty.
            ParamKind::Minutes | ParamKind::Percent => {
                has_length |= param.kind == ParamKind::Minutes;
                read.trim().chars().take_while(char::is_ascii_digit).collect()
            }
            // "For two hours" is a length, even when a small model also makes up an hour.
            ParamKind::Hour => {
                let hour = moment::hour_of(read).filter(|hour| !has_length || moment::says_hour(words.unwrap_or_default(), *hour));
                hour.map_or_else(|| NONE.into(), |hour| format!("{:02}:{:02}", hour.hour(), hour.minute()))
            }
            _ => read.to_owned(),
        })
    });
    catalog::command(tool, &texts.collect::<Option<Vec<_>>>()?, now)
}

/// Puts the steps together, so "open Spotify and play jazz" plays it there. The same thing twice in a row is done once.
pub fn verdict(mut steps: Vec<Step>, shape: AnswerShape) -> Verdict {
    steps.dedup_by(|one, other| one.command == other.command);
    if steps.is_empty() {
        return Verdict::Answer { shape };
    }
    let commands = in_context(steps.iter().map(|step| step.command.clone()).collect());
    Verdict::Act { steps: steps.into_iter().zip(commands).map(|(step, command)| Step { command, ..step }).collect() }
}
