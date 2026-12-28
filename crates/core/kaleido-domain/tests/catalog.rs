//! What a model may propose: only the listed tools, only with values they accept.
use jiff::{ZonedDateTime, civil::date, tz::TimeZone};
use kaleido_domain::{AppRole, BrainProvider, BrainSettings, CallAction, Command, Conversation, MissingDetail, Question, SystemTool, catalog::{ParamKind, TOOLS, read}};

fn now() -> ZonedDateTime {
    date(2026, 12, 25).at(15, 0, 0, 0).to_zoned_datetime(TimeZone::UTC).unwrap()
}

fn sample(kind: ParamKind) -> &'static str {
    match kind {
        ParamKind::Text | ParamKind::Formula => "12*7",
        ParamKind::Moment => "2026-12-28T16:00",
        ParamKind::MaybeText => "none",
        ParamKind::Hour => "18:30",
        ParamKind::Minutes | ParamKind::Percent | ParamKind::Count => "30",
        ParamKind::Site => "example.com/a",
        ParamKind::OneOf(words) => words[0],
    }
}

#[test]
fn every_tool_is_described_and_understood() {
    let prompt = Conversation::default().ask(Question::from("hi"), &BrainSettings { provider: BrainProvider::Claude, ..Default::default() }, "", &now()).instructions;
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
        "delete|everything", "shell|rm -rf /", "open_app", "open_app|named|", "open_app|named|  ", "open_app|toaster|x", "show_battery|now", "set_volume|exact|101",
        "set_volume|exact|none", "set_volume|loud|none", "start_timer|0", "start_timer|100000", "search|tor|x|any", "search|web|x", "count_aloud|1|1000000001",
        "count_aloud|1|1.5", "control_music|delete|any", "control_music|pause", "browser_tab|print|chrome", "browser_tab|new|opera", "open_website|file:///etc|chrome",
        "open_website|javascript:alert(1)|any", "open_website|a b.com|any", "voice_call|record", "create_event|Ana|2026-12-28T16:00|many|never",
        "create_reminder|x|soon|never", "SHOW_BATTERY", "open_app|mail|Mail\nclose_app|mail|Mail", "Sure: show_battery", "calculate|hello",
    ] {
        assert_eq!(read(answer, &now()), None, "{answer}");
    }
}

#[test]
fn tools_that_change_things_still_wait_for_a_yes() {
    for answer in [
        "live_stream|go_live", "close_app|named|Slack", "browser_tab|close|any", "run_shortcut|Home", "create_note|x", "create_reminder|x|none|never",
        "create_event|Ana|2026-12-28T16:00|30|never",
    ] {
        assert!(read(answer, &now()).unwrap().needs_confirmation(), "{answer}");
    }
}

#[test]
fn values_mean_what_their_names_say() {
    assert_eq!(read("show_twitch_chat", &now()), Some(Command::ShowChat { on: true }));
    assert_eq!(read("hide_twitch_chat", &now()), Some(Command::ShowChat { on: false }));
    let role = Some(AppRole::Calendar);
    assert_eq!(read("open_app|calendar|calendario", &now()), Some(Command::System { tool: SystemTool::OpenApp { name: "calendario".into(), role } }));
    assert_eq!(read("open_app|browser|example.com", &now()), Some(Command::System { tool: SystemTool::OpenSite { address: "example.com".into() } }));
    assert_eq!(read("set_microphone|off", &now()), Some(Command::System { tool: SystemTool::MuteMicrophone { on: true } }));
    assert_eq!(read("voice_call|leave", &now()), Some(Command::Call { action: CallAction::Leave }));
    assert_eq!(read("create_event|Ana|2026-12-28|30|never", &now()), Some(Command::Incomplete { missing: MissingDetail::Time }));
    assert_eq!(read("create_reminder|none|none|never", &now()), Some(Command::Incomplete { missing: MissingDetail::Title }));
}
