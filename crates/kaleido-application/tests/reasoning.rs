//! A request is thought over before it is done.
use jiff::{ZonedDateTime, civil::date, tz::TimeZone};
use kaleido_application::{Assistant, AssistantEffect as Effect, AssistantEvent as Event, Brain, BrainError, LocalModel, consult, think};
use kaleido_domain::{BrainProvider, BrainSettings, Command, Conversation, MusicAction, MusicService, Prompt, Questionnaire, Step, SystemTool, Verdict};
use std::{collections::VecDeque, sync::Mutex};

/// Answers each form with what the test wrote.
struct Scripted(Mutex<VecDeque<Option<Vec<String>>>>);

impl Scripted {
    fn new(answers: &[Option<&[&str]>]) -> Self {
        Self(Mutex::new(answers.iter().map(|answer| answer.map(|words| words.iter().map(|word| (*word).to_owned()).collect())).collect()))
    }
}

impl LocalModel for Scripted {
    async fn fill(&self, _: &Questionnaire) -> Option<Vec<String>> {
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
        let prompt = Conversation::default().ask("why?".into(), None, false, &settings, &now());
        let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
        runtime.block_on(consult(&Outside, &Scripted::new(&[]), &prompt, "")).unwrap()
    };
    assert_eq!(answer(BrainProvider::OnDevice), "from this computer");
    assert_eq!(answer(BrainProvider::Claude), "from outside");
}

fn now() -> ZonedDateTime {
    date(2026, 12, 25).at(15, 0, 0, 0).to_zoned_datetime(TimeZone::UTC).unwrap()
}

fn verdict(request: &str, answers: &[Option<&[&str]>]) -> Option<Verdict> {
    tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(think(&Scripted::new(answers), request, &now()))
}

fn commands(verdict: Option<Verdict>) -> Vec<Command> {
    match verdict {
        Some(Verdict::Act { steps }) => steps.into_iter().map(|step| step.command).collect(),
        other => panic!("{other:?}"),
    }
}

fn asked(text: &str, can_ask: bool) -> (Assistant, u64) {
    let mut assistant = Assistant::default();
    let effects = assistant.handle(Event::Submitted { text: text.into(), by_voice: false, can_ask, can_reason: true }, &now());
    let Some(Effect::Reason { attempt, .. }) = effects.last() else { panic!("not thought over: {effects:?}") };
    (assistant, *attempt)
}

fn jazz() -> Vec<Step> {
    vec![Step { command: Command::PlayMusic { query: "jazz".into(), service: None }, words: "jazz".into() }]
}

#[test]
fn a_loose_request_plays_music_where_the_user_said() {
    let answers: [Option<&[&str]>; 2] = [Some(&["relaxing music", "play_music", "play_music"]), Some(&["un canción relajante"])];
    let found = commands(verdict("Pon alguna canción relajante en Spotify.", &answers));
    assert_eq!(found, [Command::PlayMusic { query: "canción relajante".into(), service: Some(MusicService::Spotify) }]);
}

#[test]
fn each_request_is_thought_over_apart() {
    let answers: [Option<&[&str]>; 3] = [Some(&["", "", "open_app"]), Some(&["", "", "play_music"]), Some(&["algo de rock"])];
    let found = commands(verdict("abre Spotify y ponme algo de rock", &answers));
    let [Command::System { tool: SystemTool::OpenApp { .. } }, Command::PlayMusic { query, service }] = &found[..] else { panic!("{found:?}") };
    assert_eq!((query.as_str(), *service), ("algo de rock", Some(MusicService::Spotify)));
}

#[test]
fn a_model_that_fails_gives_no_verdict() {
    assert_eq!(verdict("pon algo tranquilo", &[None]), None);
}

#[test]
fn a_question_is_not_an_action() {
    assert_eq!(verdict("por qué el cielo es azul", &[Some(&["", "", "answer"])]), Some(Verdict::Answer));
}

#[test]
fn an_order_word_for_word_does_not_wait_for_the_model() {
    let mut assistant = Assistant::default();
    let effects = assistant.handle(Event::Submitted { text: "Pausa".into(), by_voice: false, can_ask: true, can_reason: true }, &now());
    let expected = Command::Music { action: MusicAction::Pause, service: None };
    assert!(matches!(effects.last(), Some(Effect::Perform { command, .. }) if *command == expected), "{effects:?}");
}

#[test]
fn without_a_verdict_the_words_are_read_literally() {
    let (mut assistant, attempt) = asked("turn up the volume please now", false);
    assert!(assistant.view().is_thinking);
    let effects = assistant.handle(Event::Reasoned { attempt, verdict: None }, &now());
    assert!(matches!(effects[..], [Effect::Perform { command: Command::System { tool: SystemTool::ChangeVolume { .. } }, .. }]), "{effects:?}");
}

#[test]
fn a_doubt_goes_to_a_better_model_or_to_the_user() {
    let (mut assistant, attempt) = asked("something about jazz", true);
    let effects = assistant.handle(Event::Reasoned { attempt, verdict: Some(Verdict::Doubt { steps: jazz() }) }, &now());
    assert!(matches!(effects[..], [Effect::Ask { .. }]), "{effects:?}");

    let (mut assistant, attempt) = asked("something about jazz", false);
    assert!(assistant.handle(Event::Reasoned { attempt, verdict: Some(Verdict::Doubt { steps: jazz() }) }, &now()).is_empty());
    assert_eq!(assistant.view().pending, Some(jazz()[0].command.clone()));
    let effects = assistant.handle(Event::Confirmed, &now());
    assert!(matches!(effects[..], [Effect::Perform { .. }]), "{effects:?}");
}

#[test]
fn a_late_verdict_is_dropped() {
    let (mut assistant, attempt) = asked("something about jazz", false);
    assistant.handle(Event::Cancelled, &now());
    assert!(assistant.handle(Event::Reasoned { attempt, verdict: Some(Verdict::Act { steps: jazz() }) }, &now()).is_empty());
}
