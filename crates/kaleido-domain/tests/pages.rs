//! Which pages exist and which one opens.
use kaleido_domain::{Module, Mood, MoodSigns, NoticeKind, Page, mood, page_to_open, pages};

#[test]
fn a_waiting_agent_brings_its_page_back() {
    assert_eq!(pages(&[Module::Music, Module::Today], false), [Page::Assistant, Page::Day, Page::Music]);
    assert_eq!(pages(&[], true), [Page::Assistant, Page::Agents]);
    assert_eq!(pages(&[Module::Focus, Module::Presence], false), [Page::Assistant, Page::Day, Page::Mac]);
}

#[test]
fn a_request_opens_before_news_and_news_before_the_last_page() {
    let kept = [Module::Music, Module::Focus];
    assert_eq!(page_to_open(Page::Music, &kept, false, None), Page::Music);
    assert_eq!(page_to_open(Page::Music, &kept, false, Some(NoticeKind::TimerFinished)), Page::Day);
    assert_eq!(page_to_open(Page::Music, &kept, true, Some(NoticeKind::TimerFinished)), Page::Agents);
    assert_eq!(page_to_open(Page::Mac, &kept, false, None), Page::Assistant);
}

#[test]
fn the_mark_shows_the_most_urgent_thing() {
    assert_eq!(mood(MoodSigns::default()), Mood::Asleep);
    assert_eq!(mood(MoodSigns { waits_for_user: true, has_result: true, is_active: true, ..Default::default() }), Mood::NeedsYou);
    assert_eq!(mood(MoodSigns { news: Some(NoticeKind::AgentFinished), is_active: true, ..Default::default() }), Mood::Happy);
    assert_eq!(mood(MoodSigns { news: Some(NoticeKind::AgentFailed), is_active: true, ..Default::default() }), Mood::Awake);
}
