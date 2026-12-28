//! Drawings shared by every app.
use kaleido_domain::{IslandSize, MarkPiece, Stroke, handwriting, island_outline, mark_piece};

#[test]
fn a_word_is_one_stroke_and_then_its_marks() {
    let lifts = |word: &str| handwriting(word).unwrap().iter().filter(|stroke| matches!(stroke, Stroke::Move { .. })).count();
    assert_eq!([lifts("Hello"), lifts("Olá"), lifts("Ola\u{301}")], [1, 2, 2]);
    assert!(matches!(handwriting("olá").unwrap().last(), Some(Stroke::Line { .. })));
    assert_eq!([handwriting(""), handwriting("hi there")], [None, None]);
}

#[test]
fn the_leaves_of_the_mark_are_mirrors() {
    let ends = |piece| mark_piece(piece).iter().map(|stroke| match *stroke {
        Stroke::Move { x, y } | Stroke::Line { x, y } | Stroke::Curve { x, y, .. } => (x, y),
    }).collect::<Vec<_>>();
    let mirrored: Vec<_> = ends(MarkPiece::Upper).into_iter().map(|(x, y)| (x, 96.0 - y)).collect();
    assert_eq!(ends(MarkPiece::Lower), mirrored);
}

#[test]
fn the_island_spans_the_edge_and_its_drop_stays_inside() {
    let island = IslandSize { width: 224.0, height: 38.0, shoulder: 8.0, radius: 12.0, swell: 9.0, lean: 500.0 };
    let outline = island_outline(island);
    assert!(matches!(outline.first(), Some(Stroke::Move { x: 0.0, y: 0.0 })));
    assert!(matches!(outline.last(), Some(Stroke::Curve { x: 224.0, y: 0.0, .. })));
    let ends: Vec<_> = outline.iter().map(|stroke| match *stroke {
        Stroke::Move { x, y } | Stroke::Line { x, y } | Stroke::Curve { x, y, .. } => (x, y),
    }).collect();
    assert!(ends.iter().all(|(x, y)| (0.0..=224.0).contains(x) && (0.0..=47.0).contains(y)), "{ends:?}");
    assert!(ends.iter().any(|(_, y)| *y == 47.0));
    // While it opens it may be thinner than its corners.
    let thin = island_outline(IslandSize { width: 20.0, height: 4.0, ..island });
    assert!(thin.iter().all(|stroke| !format!("{stroke:?}").contains("NaN")));
}
