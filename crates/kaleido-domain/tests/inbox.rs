//! News survives until dismissed.
use jiff::Timestamp;
use kaleido_domain::{Inbox, Notice, NoticeKind};

fn at(seconds: i64) -> Timestamp {
    Timestamp::from_second(seconds).unwrap()
}

fn notice(kind: NoticeKind, source: &str) -> Notice {
    Notice { id: 0, kind, source: source.into(), subject: String::new(), detail: String::new(), at: at(0), is_seen: false }
}

#[test]
fn seeing_a_notice_does_not_remove_it() {
    let mut inbox = Inbox::default();
    inbox.post(notice(NoticeKind::TimerFinished, "timer"));
    inbox.post(notice(NoticeKind::AgentFinished, "s1"));
    inbox.mark_seen();
    let kept = inbox.notices(at(60));
    assert_eq!(kept.iter().map(|n| n.source.as_str()).collect::<Vec<_>>(), ["s1", "timer"]);
    assert!(kept.iter().all(|n| n.is_seen));
    inbox.dismiss(kept[0].id);
    assert_eq!(inbox.notices(at(60)).len(), 1);
    assert!(inbox.notices(at(25 * 3600)).is_empty());
}

#[test]
fn one_source_keeps_only_its_latest_news() {
    let mut inbox = Inbox::default();
    inbox.post(notice(NoticeKind::AgentWaitsInTerminal, "s1"));
    inbox.resolve("s1");
    assert!(inbox.notices(at(0)).is_empty());
    inbox.post(notice(NoticeKind::AgentFinished, "s1"));
    inbox.post(notice(NoticeKind::AgentFailed, "s1"));
    inbox.resolve("s1");
    assert_eq!(inbox.notices(at(0)).iter().map(|n| n.kind).collect::<Vec<_>>(), [NoticeKind::AgentFailed]);
}
