//! A request is thought over before it is done.
use jiff::{ZonedDateTime, civil::date, tz::TimeZone};
use kaleido_application::{Assistant, AssistantEffect as Effect, AssistantEvent as Event, Brain, BrainError, LocalModel, consult, think};
use kaleido_domain::{Answers, BrainProvider, BrainSettings, Command, Conversation, Mind, MusicService, Prompt, Question, Questionnaire, AnswerShape, Step, SystemTool, Verdict};
use std::{collections::VecDeque, sync::Mutex};

/// Answers each form with the rows the test wrote.
struct Scripted(Mutex<VecDeque<Option<Vec<Vec<String>>>>>);

type Rows<'a> = Option<&'a [&'a [&'a str]]>;

impl Scripted {
    fn new(answers: &[Rows]) -> Self {
        let row = |row: &&[&str]| row.iter().map(|word| (*word).to_owned()).collect();
        Self(Mutex::new(answers.iter().map(|answer| answer.map(|rows| rows.iter().map(row).collect())).collect()))
    }
}

impl LocalModel for Scripted {
    async fn fill(&self, _: &Questionnaire) -> Option<Vec<Vec<String>>> {
        self.0.lock().unwrap().pop_front().flatten()
    }

    async fn write(&self, _: &Prompt) -> Result<String, BrainError> {
        Ok("from this computer".into())
    }
}

/// A provider that is not on this computer.
struct Outside;

impl Brain for Outside {
    async fn complete(&self, _: &Prompt, _: &str) -> Result<String, BrainError> {
        Ok("from outside".into())
    }

    async fn models(&self, _: &BrainSettings, _: &str) -> Result<Vec<String>, BrainError> {
        Err(BrainError::NotReady)
    }
}

#[test]
fn a_question_goes_only_to_the_chosen_model() {
    let answer = |provider| {
        let settings = BrainSettings { provider, ..Default::default() };
        let prompt = Conversation::default().ask(Question::from("why?"), &settings, "", &now());
        let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
        runtime.block_on(consult(&Outside, &Scripted::new(&[]), &prompt, "")).unwrap()
    };
    assert_eq!(answer(BrainProvider::OnDevice), "from this computer");
    assert_eq!(answer(BrainProvider::Claude), "from outside");
}

fn now() -> ZonedDateTime {
    date(2026, 12, 25).at(15, 0, 0, 0).to_zoned_datetime(TimeZone::UTC).unwrap()
}

fn verdict(request: &str, answers: &[Rows]) -> Option<Verdict> {
    tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(think(&Scripted::new(answers), request, &now()))
}

fn commands(verdict: Option<Verdict>) -> Vec<Command> {
    match verdict {
        Some(Verdict::Act { steps }) => steps.into_iter().map(|step| step.command).collect(),
        other => panic!("{other:?}"),
    }
}

fn asked(text: &str, answers: Answers) -> (Assistant, u64) {
    let mut assistant = Assistant::default();
    let mind = Mind { reasons: true, answers };
    let effects = assistant.handle(Event::Submitted { text: text.into(), by_voice: false, mind }, &now());
    let Some(Effect::Reason { attempt, .. }) = effects.last() else { panic!("not thought over: {effects:?}") };
    (assistant, *attempt)
}

fn act(command: Command) -> Option<Verdict> {
    Some(Verdict::Act { steps: vec![Step { command, words: "words".into() }] })
}

fn jazz() -> Command {
    Command::PlayMusic { query: "jazz".into(), service: None }
}

#[test]
fn the_tool_is_chosen_first_and_its_values_are_read_after() {
    let answers: [Rows; 2] = [Some(&[&["relaxing music starts", "play_music"]]), Some(&[&["canción relajante", "spotify"]])];
    let found = commands(verdict("Pon alguna canción relajante en Spotify.", &answers));
    assert_eq!(found, [Command::PlayMusic { query: "canción relajante".into(), service: Some(MusicService::Spotify) }]);
}

#[test]
fn several_things_are_done_in_order_and_together() {
    let answers: [Rows; 3] = [Some(&[&["Spotify opens", "open_app"], &["rock starts", "play_music"]]), Some(&[&["named", "Spotify"]]), Some(&[&["algo de rock", "any"]])];
    let found = commands(verdict("abre Spotify y ponme algo de rock", &answers));
    let [Command::System { tool: SystemTool::OpenApp { .. } }, Command::PlayMusic { query, service }] = &found[..] else { panic!("{found:?}") };
    assert_eq!((query.as_str(), *service), ("algo de rock", Some(MusicService::Spotify)));
}

#[test]
fn a_model_that_fails_gives_no_verdict() {
    assert_eq!(verdict("pon algo tranquilo", &[None]), None);
    assert_eq!(verdict("pon algo tranquilo", &[Some(&[&["music", "play_music"]]), None]), None);
}

#[test]
fn small_talk_and_invalid_values_become_an_answer() {
    assert_eq!(verdict("cómo estás", &[Some(&[&["friendly words", "talk"]])]), Some(Verdict::Answer { shape: AnswerShape::Words }));
    assert_eq!(verdict("métete al banco", &[Some(&[&["the bank opens", "open_website"]]), Some(&[&["none", "any"]])]), Some(Verdict::Answer { shape: AnswerShape::Words }));
}

#[test]
fn the_shape_the_model_chose_reaches_the_answer() {
    let shown = verdict("cómo hago un nudo", &[Some(&[&["the way to do it", "show_steps"]])]);
    let (mut assistant, attempt) = asked("cómo hago un nudo", Answers::Computer);
    let effects = assistant.handle(Event::Reasoned { attempt, verdict: shown }, &now());
    assert!(matches!(&effects[..], [Effect::Ask { question, .. }] if question.shape == AnswerShape::Steps), "{effects:?}");
}

#[test]
fn with_a_model_no_phrase_skips_the_thinking() {
    for text in ["Pausa", "what can you do?", "set a timer for 5 minutes"] {
        asked(text, Answers::Computer);
        let mut assistant = Assistant::default();
        let mind = Mind { reasons: false, answers: Answers::Outside };
        let effects = assistant.handle(Event::Submitted { text: text.into(), by_voice: false, mind }, &now());
        assert!(matches!(effects.last(), Some(Effect::Ask { .. })), "{effects:?}");
    }
}

#[test]
fn a_model_that_cannot_think_is_never_replaced_by_the_words() {
    let (mut assistant, attempt) = asked("turn up the volume", Answers::Computer);
    let effects = assistant.handle(Event::Reasoned { attempt, verdict: None }, &now());
    assert!(matches!(effects[..], [Effect::Ask { .. }]), "{effects:?}");

    let (mut assistant, attempt) = asked("turn up the volume", Answers::Nobody);
    assert!(assistant.handle(Event::Reasoned { attempt, verdict: None }, &now()).is_empty());
    assert!(assistant.view().unanswered.is_some());
}

#[test]
fn only_a_chosen_and_ready_model_takes_part() {
    assert!(Mind::of(BrainProvider::Off, true, true).is_literal());
    assert!(Mind::of(BrainProvider::OnDevice, false, false).is_literal());
    assert_eq!(Mind::of(BrainProvider::OnDevice, true, true), Mind { reasons: true, answers: Answers::Computer });
    assert_eq!(Mind::of(BrainProvider::Claude, true, true), Mind { reasons: true, answers: Answers::Outside });
    // A provider without its key does not hand its questions to anyone else.
    assert_eq!(Mind::of(BrainProvider::Claude, true, false), Mind { reasons: true, answers: Answers::Nobody });
}

#[test]
fn a_question_about_copied_text_reads_it_first() {
    let (mut assistant, attempt) = asked("de qué trata esto", Answers::Computer);
    let effects = assistant.handle(Event::Reasoned { attempt, verdict: act(Command::AskAboutClipboard) }, &now());
    assert_eq!(effects, [Effect::ReadCopied { question: "words".into() }]);
}

#[test]
fn a_late_verdict_is_dropped() {
    let (mut assistant, attempt) = asked("something about jazz", Answers::Nobody);
    assistant.handle(Event::Cancelled, &now());
    assert!(assistant.handle(Event::Reasoned { attempt, verdict: act(jazz()) }, &now()).is_empty());
}
