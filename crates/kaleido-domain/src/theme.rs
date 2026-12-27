//! Looks of the island.
use serde::{Deserialize, Serialize};

/// Tint of the open island. Its top edge is always black, to blend with the camera housing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    /// Pure black.
    #[default]
    Black,
    /// Neutral gray.
    Graphite,
    /// Warm red.
    Dusk,
    /// Deep blue.
    Ocean,
    /// Dark green.
    Forest,
    /// Violet.
    Orchid,
}

impl Theme {
    /// Every look, the default first.
    pub const ALL: [Self; 6] = [Self::Black, Self::Graphite, Self::Dusk, Self::Ocean, Self::Forest, Self::Orchid];
}
