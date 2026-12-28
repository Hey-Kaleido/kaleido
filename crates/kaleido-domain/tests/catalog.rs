//! What a model may propose: only the listed tools, only with values they accept.
use jiff::{ZonedDateTime, civil::date, tz::TimeZone};
use kaleido_domain::{AppRole, BrainProvider, BrainSettings, CallAction, Command, Conversation, SystemTool, catalog::{ParamKind, TOOLS, read}};

fn now() -> ZonedDateTime {
    date(2026, 12, 25).at(15, 0, 0, 0).to_zoned_datetime(TimeZone::UTC).unwrap()
}

fn sample(kind: ParamKind) -> &'static str {
    match kind {
        ParamKind::Text => "Calendar",
        ParamKind::Moment => "2026-12-28T16:00",
        ParamKind::MaybeMoment => "-",
        ParamKind::Minutes | ParamKind::Percent | ParamKind::Count => "30",
        ParamKind::Site => "example.com/a",
        ParamKind::OneOf(words) => words[0],
    }
}

#[test]
fn every_tool_is_described_and_understood() {
    let prompt = Conversation::default().ask("hi".into(), None, false, &BrainSettings { provider: BrainProvider::Claude, ..Default::default() }, &now()).instructions;
    for tool in TOOLS {
        let line = tool.params.iter().fold(tool.id.to_string(), |line, param| format!("{line}|{}", sample(param.kind)));
        assert!(read(&line, &now()).is_some(), "{line}");
        assert!(prompt.contains(&format!("\n{}", tool.id)) && prompt.contains(tool.purpose), "{}", tool.id);
    }
    // Claude Code would read an at sign as a file.
    assert!(!prompt.contains('@'));
}

#[test]
fn nothing_outside_the_list_is_accepted() {
    for answer in [
        "DELETE|everything", "SHELL|rm -rf /", "OPEN", "OPEN|", "OPEN|  ", "BATTERY|now", "VOLUME|101", "VOLUME|loud", "TIMER|0", "TIMER|100000", "SEARCH|tor|x",
        "SEARCH|web", "COUNT|1|1000000001", "COUNT|1|1.5", "MUSIC|delete|any", "MUSIC|play", "TAB|chrome|print", "TAB|opera|new", "SITE_IN|chrome|file:///etc", "CALL|record", "SITE|javascript:alert(1)", "SITE|file:///etc", "SITE|a b.com", "EVENT|2026-12-28|30|Ana",
        "EVENT|2026-12-28T16:00|many|Ana", "REMINDER|soon|x", "open|Calendar", "OPEN|Mail\nQUIT|Mail", "Sure: BATTERY",
    ] {
        assert_eq!(read(answer, &now()), None, "{answer}");
    }
}

#[test]
fn tools_that_change_things_still_wait_for_a_yes() {
    for answer in ["OBS|go-live", "QUIT|Slack", "TAB|any|close", "SHORTCUT|Home", "NOTE|x", "REMINDER|-|x", "EVENT|2026-12-28T16:00|30|Ana"] {
        assert!(read(answer, &now()).unwrap().needs_confirmation(), "{answer}");
    }
}

#[test]
fn proposals_use_the_same_words_as_the_user() {
    assert_eq!(read("OPEN|calendar", &now()), Some(Command::System { tool: SystemTool::OpenApp { name: "calendar".into(), role: Some(AppRole::Calendar) } }));
    assert_eq!(read("MICROPHONE|off", &now()), Some(Command::System { tool: SystemTool::MuteMicrophone { on: true } }));
    assert_eq!(read("CALL|leave", &now()), Some(Command::Call { action: CallAction::Leave }));
}
