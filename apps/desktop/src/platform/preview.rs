//! A Mac only shows the interface while it is being made: nothing here touches the system.
use crate::ports::Adapters;
use slint::{BackendSelector, PlatformError, winit_030::winit::window::WindowAttributes};

/// Holds nothing.
pub struct Power;

impl Power {
    /// Holds nothing yet.
    pub fn new() -> Self {
        Self
    }

    /// Does nothing.
    pub fn hold(&self, _keep_display_awake: bool) {}
    /// Does nothing.
    pub fn release(&self) {}
}

/// Shows the motion.
pub fn prefers_no_motion() -> bool {
    false
}

/// A plain window.
pub fn dress(attributes: WindowAttributes) -> WindowAttributes {
    attributes
}

/// The usual event loop.
pub fn start_loop(selector: BackendSelector) -> Result<(), PlatformError> {
    selector.select()
}

/// Invented data.
pub fn adapters() -> Adapters {
    super::pretend::adapters()
}
