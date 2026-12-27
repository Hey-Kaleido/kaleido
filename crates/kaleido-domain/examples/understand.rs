//! Prints what Kaleido understands: `cargo run -p kaleido-domain --example understand -- "remind me to call Ana at 5"`.
//!
//! The clock is the one of `examples.toml`: Friday, December 25, 2026, 15:00 UTC.
fn main() {
    let now = "2026-12-25T15:00:00+00:00[UTC]".parse().expect("a valid date");
    for sentence in std::env::args().skip(1) {
        let does = format!("{:?}", kaleido_domain::interpret(&sentence, &now));
        let quote = if does.contains('\'') { "'''" } else { "'" };
        println!("[[example]]\nsay = {sentence:?}\ndoes = {quote}{does}{quote}\n");
    }
}
