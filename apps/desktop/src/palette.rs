//! Shared colors of `design/tokens.json`.
include!(concat!(env!("OUT_DIR"), "/palette.rs"));

/// What failed.
pub const RED: slint::Color = slint::Color::from_argb_encoded(0xFFFF453A);
/// What works on its own.
pub const BLUE: slint::Color = slint::Color::from_argb_encoded(0xFF0A84FF);
/// Secondary text.
pub const QUIET: slint::Color = slint::Color::from_argb_encoded(0x99EBEBF5);
/// Plain text.
pub const WHITE: slint::Color = slint::Color::from_argb_encoded(0xFFFFFFFF);
