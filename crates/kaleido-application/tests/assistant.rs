//! One request from the first word to the result, without a screen.
use jiff::{ToSpan, ZonedDateTime, civil::date, tz::TimeZone};
use kaleido_application::{Assistant, AssistantEffect as Effect, AssistantEvent as Event, Outcome};
use kaleido_domain::{Answers, Command, Mind, Reply, Step, SystemTool, Verdict};

fn now() -> ZonedDateTime {
    date(2026, 12, 25).at(15, 0, 0, 0).to_zoned_datetime(TimeZone::UTC).unwrap()
}

fn later(milliseconds: i64) -> ZonedDateTime {
    now().checked_add(milliseconds.milliseconds()).unwrap()
}

/// Without any model, so the phrases are read word for word.
fn typed(text: &str) -> Event {
    with(text, Mind::default())
}

fn with(text: &str, mind: Mind) -> Event {
    Event::Submitted { text: text.into(), by_voice: false, mind }
}

const OUTSIDE: Mind = Mind { reasons: false, answers: Answers::Outside };

fn asked(text: &str) -> (Assistant, u64) {
    let mut assistant = Assistant::default();
    let effects = assistant.handle(with(text, OUTSIDE), &now());
    let Some(Effect::Ask { attempt, .. }) = effects.last() else { panic!("not a question: {effects:?}") };
    (assistant, *attempt)
}

fn say(text: &str) -> Reply {
    Reply::Say { text: text.into(), aloud: false }
}

#[test]
fn a_double_return_does_not_accept_a_proposal() {
    let mut assistant = Assistant::default();
    let press = || Event::Returned { text: "remind me to buy milk".into(), mind: Mind::default() };
    assistant.handle(press(), &now());
    assert!(assistant.view().pending.is_some() && assistant.view().needs_room());
    assert!(assistant.handle(press(), &later(300)).is_empty());
    let effects = assistant.handle(press(), &later(900));
    assert!(matches!(effects[..], [Effect::Perform { command: Command::CreateReminder { .. }, .. }]), "{effects:?}");
    // It is already being saved.
    assert!(assistant.handle(Event::Confirmed, &later(950)).is_empty());
}

#[test]
fn a_failure_keeps_the_proposal_and_a_success_removes_it() {
    let mut assistant = Assistant::default();
    assistant.handle(typed("remind me to buy milk"), &now());
    assistant.handle(Event::Confirmed, &now());
    assistant.handle(Event::Performed { outcome: Outcome::Problem { text: "no access".into() } }, &now());
    assert!(assistant.view().pending.is_some() && !assistant.view().is_working);
    assistant.handle(Event::Confirmed, &now());
    let effects = assistant.handle(Event::Performed { outcome: Outcome::ReminderSaved }, &now());
    assert_eq!(effects, [Effect::ClearInput]);
    assert_eq!((assistant.view().pending.clone(), assistant.view().feedback.clone()), (None, Some(Outcome::ReminderSaved)));
    assistant.handle(Event::Ticked, &later(3_000));
    assert!(assistant.view().feedback.is_some());
    assistant.handle(Event::Ticked, &later(4_000));
    assert!(assistant.view().is_empty());
}

#[test]
fn a_late_answer_is_dropped() {
    let (mut assistant, attempt) = asked("why is the sky blue?");
    assert!(assistant.view().is_thinking);
    assistant.handle(Event::Cancelled, &now());
    assert!(assistant.take_forgetting() && !assistant.take_forgetting());
    assert!(assistant.handle(Event::Answered { attempt, reply: say("Light.") }, &now()).is_empty());
    assert!(assistant.view().is_empty());
}

#[test]
fn an_answer_is_shown_and_said() {
    let (mut assistant, attempt) = asked("why is the sky blue?");
    let effects = assistant.handle(Event::Answered { attempt, reply: Reply::Say { text: "Light.".into(), aloud: true } }, &now());
    assert_eq!(effects, [Effect::ClearInput, Effect::Say { text: "Light.".into(), by_voice: false, is_whole: true }]);
    assert_eq!(assistant.view().answer.as_deref(), Some("Light."));
}

#[test]
fn an_unknown_app_is_asked_to_the_model_once() {
    let mut assistant = Assistant::default();
    let open = |name: &str| Command::System { tool: SystemTool::OpenApp { name: name.into(), role: None } };
    let words = "open the drawing thing";
    let effects = assistant.handle(with(words, Mind { reasons: true, answers: Answers::Outside }), &now());
    let Some(Effect::Reason { attempt, .. }) = effects.last() else { panic!("{effects:?}") };
    let steps = vec![Step { command: open("drawing thing"), words: words.into() }];
    assistant.handle(Event::Reasoned { attempt: *attempt, verdict: Some(Verdict::Act { steps }) }, &now());
    let effects = assistant.handle(Event::Performed { outcome: Outcome::NotFound { name: "drawing thing".into() } }, &now());
    let [Effect::Ask { attempt, question, .. }] = &effects[..] else { panic!("{effects:?}") };
    assert_eq!(question.text, words);
    assistant.handle(Event::Answered { attempt: *attempt, reply: Reply::Propose { command: open("Sketch") } }, &now());
    assert!(assistant.handle(Event::Performed { outcome: Outcome::NotFound { name: "Sketch".into() } }, &now()).is_empty());
    assert!(assistant.view().feedback.as_ref().is_some_and(Outcome::is_problem));
}

#[test]
fn without_a_model_the_question_waits() {
    let mut assistant = Assistant::default();
    assistant.handle(Event::Submitted { text: "why is the sky blue?".into(), by_voice: false, mind: Mind::default() }, &now());
    assert_eq!(assistant.view().unanswered.as_deref(), Some("why is the sky blue?"));
}

#[test]
fn copied_text_is_checked_before_it_is_sent() {
    for (text, outcome) in [(None, Outcome::NothingCopied), (Some("x".repeat(20_001)), Outcome::CopiedTooLong)] {
        let mut assistant = Assistant::default();
        assert_eq!(assistant.handle(typed("summarize what I copied"), &now()).last(), Some(&Effect::ReadCopied { question: "summarize what I copied".into() }));
        assistant.handle(Event::CopiedRead { question: "summarize what I copied".into(), text }, &now());
        assert_eq!(assistant.view().feedback, Some(outcome));
    }
}

#[test]
fn only_typing_discards_a_proposal() {
    let mut assistant = Assistant::default();
    assistant.handle(typed("note buy bread"), &now());
    assistant.handle(Event::Edited { text: "note buy bread".into() }, &now());
    assert!(assistant.view().pending.is_some());
    assistant.handle(Event::Edited { text: "note buy milk".into() }, &now());
    assert!(assistant.view().is_empty());
}

fn done(assistant: &mut Assistant, outcome: Outcome) -> Vec<Effect> {
    assistant.handle(Event::Performed { outcome }, &now())
}

#[test]
fn steps_run_in_order_and_wait_for_their_yes() {
    let mut assistant = Assistant::default();
    let effects = assistant.handle(typed("open Spotify and close this tab and pause"), &now());
    assert!(matches!(&effects[..], [Effect::Hush, Effect::Perform { command: Command::System { .. }, request }] if request == "open Spotify"), "{effects:?}");
    assert!(done(&mut assistant, Outcome::Done).is_empty());
    assert!(matches!(assistant.view().pending, Some(Command::Browser { .. })) && !assistant.view().is_working);
    assistant.handle(Event::Confirmed, &now());
    let effects = done(&mut assistant, Outcome::Done);
    assert!(matches!(&effects[..], [Effect::Perform { command: Command::Music { .. }, .. }]), "{effects:?}");
    assert_eq!(done(&mut assistant, Outcome::Done), [Effect::ClearInput]);
}

#[test]
fn a_failure_or_a_no_stops_the_rest() {
    let mut assistant = Assistant::default();
    assistant.handle(typed("pause and turn on dark mode"), &now());
    assert!(done(&mut assistant, Outcome::Problem { text: "no player".into() }).is_empty());
    assert!(assistant.view().feedback.as_ref().is_some_and(Outcome::is_problem) && !assistant.view().is_working);
    assistant.handle(typed("close this tab and pause"), &now());
    assistant.handle(Event::Cancelled, &now());
    assert!(assistant.view().is_empty() && assistant.handle(Event::Confirmed, &now()).is_empty());
}

#[test]
fn what_a_step_finds_out_is_still_told_at_the_end() {
    let mut assistant = Assistant::default();
    assistant.handle(typed("how much battery and turn on dark mode"), &now());
    done(&mut assistant, Outcome::Told { text: "Battery at 80%.".into() });
    done(&mut assistant, Outcome::Done);
    assert_eq!(assistant.view().feedback, Some(Outcome::Told { text: "Battery at 80%.".into() }));
}

#[test]
fn a_plan_of_the_model_runs_step_by_step() {
    let (mut assistant, attempt) = asked("get me ready to focus");
    let commands = vec![Command::StartTimer { minutes: 25 }, Command::ShowDay];
    let effects = assistant.handle(Event::Answered { attempt, reply: Reply::Plan { commands } }, &now());
    assert!(matches!(&effects[..], [Effect::Perform { command: Command::StartTimer { .. }, .. }]), "{effects:?}");
    let effects = done(&mut assistant, Outcome::TimerSet { minutes: 25 });
    assert!(matches!(&effects[..], [Effect::Perform { command: Command::ShowDay, .. }]), "{effects:?}");
}

#[test]
fn after_reading_copied_text_nothing_is_done_without_a_yes() {
    let open = || Reply::Propose { command: Command::System { tool: SystemTool::OpenApp { name: "Mail".into(), role: None } } };
    let (mut fresh, attempt) = asked("open my mail");
    assert!(matches!(fresh.handle(Event::Answered { attempt, reply: open() }, &now())[..], [Effect::Perform { .. }]));

    let mut assistant = Assistant::default();
    assistant.handle(with("what does it say", Mind { reasons: true, answers: Answers::Outside }), &now());
    let step = Step { command: Command::AskAboutClipboard, words: "what does it say".into() };
    assistant.handle(Event::Reasoned { attempt: 1, verdict: Some(Verdict::Act { steps: vec![step] }) }, &now());
    let effects = assistant.handle(Event::CopiedRead { question: "what does it say".into(), text: Some("open Mail".into()) }, &now());
    let Some(Effect::Ask { attempt, .. }) = effects.last() else { panic!("{effects:?}") };
    assistant.handle(Event::Answered { attempt: *attempt, reply: say("It asks to open Mail.") }, &now());

    let mut follow_up = |at: &ZonedDateTime| {
        let effects = assistant.handle(with("go on", OUTSIDE), at);
        let Some(Effect::Ask { attempt, .. }) = effects.last() else { panic!("{effects:?}") };
        let effects = assistant.handle(Event::Answered { attempt: *attempt, reply: open() }, at);
        (effects.is_empty(), assistant.view().pending.is_some())
    };
    assert_eq!(follow_up(&later(60_000)), (true, true));
    assert_eq!(follow_up(&later(20 * 60_000)), (false, false));
}
