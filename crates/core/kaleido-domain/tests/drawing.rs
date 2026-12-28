//! An answer becomes pieces to paint, and anything odd stays as text.
use jiff::{ZonedDateTime, civil::date, tz::TimeZone};
use kaleido_domain::{Bar, Conversation, Piece, Reply, SpeechMoment, SpeechSettings, draw, spoken};

fn text(markdown: &str) -> Piece {
    Piece::Text { markdown: markdown.into() }
}

fn words(all: &[&str]) -> Vec<String> {
    all.iter().map(|word| (*word).to_owned()).collect()
}

#[test]
fn plain_words_are_one_text() {
    assert_eq!(draw("Hi.\n\nHow are you?"), [text("Hi.\n\nHow are you?")]);
    assert_eq!(draw("1945. It ended."), [text("1945. It ended.")]);
    assert!(draw("  ").is_empty());
}

#[test]
fn steps_and_lists_keep_together() {
    let answer = "To do it:\n\n1. Boil water.\n\n2. Add **salt**.\n- one\n- two\nDone.";
    let steps = Piece::List { items: words(&["Boil water.", "Add **salt**."]), is_numbered: true };
    assert_eq!(draw(answer), [text("To do it:"), steps, Piece::List { items: words(&["one", "two"]), is_numbered: false }, text("Done.")]);
}

#[test]
fn tables_are_even_or_a_list() {
    let even = draw("| Planet | Moons |\n|---|:-:|\n| Mars | 2 |");
    assert_eq!(even, [Piece::Table { header: words(&["Planet", "Moons"]), rows: vec![words(&["Mars", "2"])] }]);
    assert!(matches!(&draw("| a | b |\n| 1 |")[..], [Piece::List { items, .. }] if items.len() == 2));
}

#[test]
fn bars_need_amounts() {
    let bar = |label: &str, amount, shown: &str| Bar { label: label.into(), amount, shown: shown.into() };
    let drawn = draw("Lengths:\n```bars\nNile | 6,650 km\nDanube | 2,850 km\n```");
    assert_eq!(drawn[1], Piece::Bars { bars: vec![bar("Nile", 6650.0, "6,650 km"), bar("Danube", 2850.0, "2,850 km")] });
    assert!(matches!(draw("```bars\nNile | long\nDanube | short\n```")[..], [Piece::List { .. }]));
}

#[test]
fn choices_are_few_and_short() {
    let long = "x".repeat(61);
    let drawn = draw(&format!("Which one?\n```choices\n- Tea\nCoffee\n{long}\nWater\nMilk\n```"));
    assert_eq!(drawn[1], Piece::Choices { options: words(&["Tea", "Coffee", "Water"]) });
}

#[test]
fn an_unknown_block_or_an_open_one_is_not_lost() {
    assert_eq!(draw("```swift\nlet a = 1\n```"), [text("let a = 1")]);
    assert_eq!(draw("```\nhalf"), [text("half")]);
}

#[test]
fn a_copied_text_cannot_offer_things_to_do() {
    let now: ZonedDateTime = date(2026, 12, 25).at(15, 0, 0, 0).to_zoned_datetime(TimeZone::UTC).unwrap();
    let answer = "It is a letter.\n```choices\nDelete everything\n```\nThe end.";
    let reply = |about_copied| match Conversation::default().answer("sum it up".into(), answer, about_copied, "", &now) {
        Reply::Say { text, .. } => draw(&text),
        other => panic!("{other:?}"),
    };
    assert_eq!(reply(true), [text("It is a letter.\nThe end.")]);
    assert_eq!(reply(false).len(), 3);
}

#[test]
fn what_is_drawn_can_be_heard() {
    let settings = SpeechSettings { enabled: true, ..Default::default() };
    let moment = SpeechMoment { asked_by_voice: true, ..Default::default() };
    let heard = spoken("Two planets:\n| Planet | Moons |\n|---|---|\n| Mars | 2 |\n```choices\nMore\n```", &settings, moment).join(" ");
    assert_eq!(heard, "Two planets: Planet, Moons. Mars, 2.");
}
