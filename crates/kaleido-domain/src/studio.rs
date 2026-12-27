//! Recording and live streaming with a studio app such as OBS.

/// What the studio app can be told to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudioAction {
    /// Record to a file.
    StartRecording,
    /// Finish the file.
    StopRecording,
    /// Go live.
    StartStream,
    /// End the stream.
    StopStream,
}

impl StudioAction {
    /// Going live shows the screen to other people, so it waits for an explicit yes.
    pub fn needs_confirmation(self) -> bool {
        self == Self::StartStream
    }
}

/// What the studio app is doing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Studio {
    /// Whether it writes a file.
    pub is_recording: bool,
    /// Whether other people are watching.
    pub is_live: bool,
}
