use crate::{Command, catalog, drawing, soul};
use jiff::{Timestamp, ZonedDateTime};
use serde::{Deserialize, Serialize};

const REMEMBERED_TURNS: usize = 6;
/// The model of a computer reads a few pages at most, so it gets less of everything.
const REMEMBERED_LOCALLY: usize = 4;
/// A copied text takes the room of the oldest ones.
const REMEMBERED_WITH_COPY: usize = 2;
const LONGEST_LOCAL_TURN: usize = 800;
const LONGEST_LOCAL_COPY: usize = 5_800;
/// A conversation left alone for this long is over.
pub const FORGET_AFTER_SECONDS: i64 = 10 * 60;
/// Starts an answer that the user asked to hear whole.
const ALOUD: &str = "ALOUD|";
const CLAUDE_HOST: &str = "api.anthropic.com";

/// Who answers what the built-in commands do not cover.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BrainProvider {
    /// Nobody: only the built-in commands work.
    Off,
    /// The model that comes with the computer, lent by the native app. It needs no key and sends nothing anywhere.
    #[default]
    OnDevice,
    /// The Claude API, with the user's own key.
    Claude,
    /// Claude Code installed on this computer, with the session it already has.
    ClaudeCode,
    /// Any server that speaks the OpenAI chat format, in the cloud or on this computer.
    Compatible,
}

/// Where questions go. Never holds a key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BrainSettings {
    /// Who answers.
    pub provider: BrainProvider,
    /// Model used with Claude.
    pub claude_model: String,
    /// Base address of the compatible server.
    pub address: String,
    /// Model used with the compatible server.
    pub compatible_model: String,
}

impl Default for BrainSettings {
    fn default() -> Self {
        Self {
            provider: BrainProvider::default(),
            claude_model: "claude-opus-5-6".into(),
            address: "https://api.openai.com/v1".into(),
            compatible_model: String::new(),
        }
    }
}

impl BrainSettings {
    /// Model for the current provider.
    pub fn model(&self) -> &str {
        match self.provider {
            BrainProvider::Off | BrainProvider::OnDevice => "",
            BrainProvider::Claude | BrainProvider::ClaudeCode => &self.claude_model,
            BrainProvider::Compatible => self.compatible_model.trim(),
        }
    }

    /// The only host that may receive questions and the key; none when off, when the
    /// computer answers, when Claude Code connects by itself, or when the address is unsafe.
    pub fn host(&self) -> Option<String> {
        match self.provider {
            BrainProvider::Off | BrainProvider::OnDevice | BrainProvider::ClaudeCode => None,
            BrainProvider::Claude => Some(CLAUDE_HOST.into()),
            BrainProvider::Compatible => safe_host(&self.address),
        }
    }

    /// Whether the server runs on this computer, so a key is optional.
    pub fn is_local(&self) -> bool {
        self.provider == BrainProvider::Compatible && self.host().is_some_and(|host| is_loopback(&host))
    }
}

/// Host and port of an address that is encrypted or never leaves the computer.
fn safe_host(address: &str) -> Option<String> {
    let (scheme, rest) = address.trim().split_once("://")?;
    let host = rest.split(['/', '?', '#', '\\']).next()?.to_lowercase();
    let is_plain = !host.is_empty() && !host.contains(|letter: char| letter == '@' || letter.is_whitespace());
    let is_safe = scheme.eq_ignore_ascii_case("https") || (scheme.eq_ignore_ascii_case("http") && is_loopback(&host));
    (is_plain && is_safe).then_some(host)
}

fn is_loopback(host: &str) -> bool {
    let name = host.rsplit_once(':').filter(|(_, port)| port.bytes().all(|byte| byte.is_ascii_digit())).map_or(host, |(name, _)| name);
    matches!(name, "localhost" | "127.0.0.1" | "[::1]")
}

/// What an answer looks like. The model that reasons chooses it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AnswerShape {
    /// Plain sentences.
    #[default]
    Words,
    /// Numbered steps.
    Steps,
    /// Several ideas or things.
    List,
    /// Things side by side.
    Table,
}

/// Something for a model to answer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Question {
    /// What the user asked.
    pub text: String,
    /// The text it is about, only when the user asked about what they copied.
    pub copied: Option<String>,
    /// Whether the user said it, so the answer may be heard.
    pub by_voice: bool,
    /// What the answer should look like.
    pub shape: AnswerShape,
}

impl From<&str> for Question {
    fn from(text: &str) -> Self {
        Self { text: text.into(), ..Self::default() }
    }
}

/// One question with its answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turn {
    /// What the user asked.
    pub question: String,
    /// What came back.
    pub answer: String,
}

/// Who can write an answer right now.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Answers {
    /// Nobody.
    #[default]
    Nobody,
    /// The model of this computer.
    Computer,
    /// The provider the user chose. It can also read a request.
    Outside,
}

/// What understands a request right now.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Mind {
    /// Whether the model of this computer thinks the request over first.
    pub reasons: bool,
    /// Who answers when words are enough.
    pub answers: Answers,
}

impl Mind {
    /// Without a chosen provider no model takes part, not even the one of the computer.
    pub fn of(provider: BrainProvider, has_local: bool, is_provider_ready: bool) -> Self {
        let answers = match provider {
            BrainProvider::OnDevice if has_local => Answers::Computer,
            BrainProvider::Claude | BrainProvider::ClaudeCode | BrainProvider::Compatible if is_provider_ready => Answers::Outside,
            _ => Answers::Nobody,
        };
        Self { reasons: has_local && provider != BrainProvider::Off, answers }
    }

    /// Whether there is no model at all, so only the built-in phrases work.
    pub fn is_literal(self) -> bool {
        !self.reasons && self.answers == Answers::Nobody
    }
}

/// Everything that is sent to answer one question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt {
    /// Where it goes.
    pub settings: BrainSettings,
    /// Rules for the model.
    pub instructions: String,
    /// Recent turns, oldest first.
    pub turns: Vec<Turn>,
    /// The new question.
    pub question: String,
}

/// What came back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    /// Text for the user.
    Say {
        /// Markdown.
        text: String,
        /// Whether the user asked to hear all of it.
        aloud: bool,
    },
    /// A proposal; writing it still needs the user's yes.
    Propose {
        /// What the model understood.
        command: Command,
    },
    /// Several proposals, in order. Each one that writes something waits for its own yes.
    Plan {
        /// What the model understood.
        commands: Vec<Command>,
    },
}

/// The current conversation. Lives in memory only.
#[derive(Debug, Default)]
pub struct Conversation {
    turns: Vec<Turn>,
    last_at: Option<Timestamp>,
}

impl Conversation {
    /// Builds the request for a question, with the copied text when the question is about it.
    /// `name` is what to call the user; only a model that runs on this computer reads it.
    pub fn ask(&mut self, question: Question, settings: &BrainSettings, name: &str, now: &ZonedDateTime) -> Prompt {
        let Question { text: question, copied, by_voice: is_heard, shape } = question;
        if self.last_at.is_some_and(|at| now.timestamp().as_second() - at.as_second() > FORGET_AFTER_SECONDS) {
            self.turns.clear();
        }
        let is_small = settings.provider == BrainProvider::OnDevice;
        let has_copy = copied.is_some();
        let remembered = if has_copy { REMEMBERED_WITH_COPY } else { REMEMBERED_LOCALLY };
        let question = match copied {
            Some(copied) => {
                let copied = soul::fenced(&copied);
                let read = if is_small { cut(&copied, LONGEST_LOCAL_COPY) } else { &copied };
                let warning = if read.len() < copied.len() { "\n(It is longer. Say that you read only the beginning.)" } else { "" };
                format!("{question}\n\n<clipboard>\n{read}\n</clipboard>{warning}\n{}", soul::AFTER_COPY)
            }
            None => question,
        };
        let (instructions, turns) = if is_small {
            let recent = &self.turns[self.turns.len().saturating_sub(remembered)..];
            let short = |text: &str| cut(text, LONGEST_LOCAL_TURN).to_owned();
            let turns = recent.iter().map(|turn| Turn { question: short(&turn.question), answer: short(&turn.answer) });
            (local_instructions(settings, name, shape, is_heard, has_copy, now), turns.collect())
        } else {
            (instructions(settings, name, is_heard, now), self.turns.clone())
        };
        Prompt { settings: settings.clone(), instructions, turns, question }
    }

    /// Reads the answer and remembers the turn. An answer about copied text is only text, whatever it says.
    /// The turn keeps the mark a remote model wrote for `name`, so the name is never sent later either.
    pub fn answer(&mut self, question: String, answer: &str, about_copied: bool, name: &str, now: &ZonedDateTime) -> Reply {
        self.turns.push(Turn { question, answer: answer.trim().into() });
        self.turns.drain(..self.turns.len().saturating_sub(REMEMBERED_TURNS));
        self.last_at = Some(now.timestamp());
        let answer = &soul::with_name(answer, name);
        match catalog::read_steps(answer, now).filter(|_| !about_copied).as_deref() {
            Some([command]) => Reply::Propose { command: command.clone() },
            Some(commands) => Reply::Plan { commands: commands.to_vec() },
            None if about_copied => Reply::Say { text: soul::with_plain_links(&drawing::without_choices(answer)), aloud: false },
            None => match answer.trim().strip_prefix(ALOUD) {
                Some(text) => Reply::Say { text: text.trim().into(), aloud: true },
                None => Reply::Say { text: answer.trim().into(), aloud: false },
            },
        }
    }

    /// Forgets every turn.
    pub fn clear(&mut self) {
        self.turns.clear();
    }
}

/// The first letters of a text.
fn cut(text: &str, most: usize) -> &str {
    text.char_indices().nth(most).map_or(text, |(end, _)| &text[..end])
}

/// Rules for the model of the computer. It hears nothing about tools: it already looked for one before answering.
/// Small models refuse too much when told what they cannot do, so these say what they can.
fn local_instructions(settings: &BrainSettings, name: &str, shape: AnswerShape, is_heard: bool, has_copy: bool, now: &ZonedDateTime) -> String {
    let heard = if is_heard { soul::heard() } else { String::new() };
    let shape = match shape {
        AnswerShape::Words => "plain sentences",
        AnswerShape::Steps => "one plain sentence and then the steps as numbered lines, without titles",
        AnswerShape::List => "one plain sentence and then a list, with each line starting with -",
        AnswerShape::Table => "one plain sentence and then a Markdown table with short cells, one column for each thing",
    };
    format!(
        "{}\n\
         You also explain things, tell stories, write and correct texts, give ideas, translate and summarize. \
         Do what the user asks right away, in the same answer.\n\
         Write {shape}, 90 words at most. {heard}\n\
         Only for news, live results, prices or the user's own files and calendar, say that you cannot see them.\n\
         {}\n\
         Now it is {}.\n\
         Always answer in the language of the last message, even when earlier messages use another one.",
        soul::who(settings, name),
        soul::safety(has_copy),
        now.strftime("%A %Y-%m-%d %H:%M")
    )
}

fn instructions(settings: &BrainSettings, name: &str, is_heard: bool, now: &ZonedDateTime) -> String {
    let heard = if is_heard { soul::heard() } else { String::new() };
    format!(
        "{}\nReply in the language of the user's message.\n\
         Answer in at most 90 words. Say so when you do not know.\n\
         Start with a plain sentence that answers. Then, only when it is easier to see than to read, draw it: numbered lines for steps, \
         lines that start with - for a list, a Markdown table of two to four short columns for facts or a comparison, and for amounts of \
         the same thing a block like this one, with a label and an amount in each line:\n\
         ```bars\nNile | 6650 km\nDanube | 2850 km\n```\n\
         When there are two or three clear ways to go on, end with them as the user would say them:\n\
         ```choices\nTell me more about the Nile\n```\n\
         You cannot see the user's calendar, reminders, files, apps or screen, and you cannot browse the web.\n\
         Kaleido has a voice and says your words out loud: you can talk, count, read and tell stories. \
         Never answer that you cannot speak or that you can only write. {heard}\n\
         If something is beyond you or would take far too long, never just refuse: say so in one short, warm sentence, \
         then do a small part of it or offer the closest thing you can do.\n\
         If the user asks to hear something whole, such as a story or a text read out loud, start the answer with {ALOUD} \
         and write all of it, up to 400 words.\n\
         {}\n\
         These are the only tools. If the user asks for something one of them does, even in other words, reply with exactly one line in its format \
         and nothing else. If the user asks for several things, write one line for each, in order, five at most:\n\
         {}\n\
         If a detail is missing or two tools fit equally well, ask one short question instead. Never invent a tool or a value: write none for what the user did not say. \
         Never claim that something was saved or done: the user sees it later.\n\
         Now it is {}.",
        soul::who(settings, name),
        soul::safety(true),
        catalog::describe(),
        now.strftime("%A %Y-%m-%d %H:%M")
    )
}
