//! Connects coding agents to Kaleido through their official hooks.
mod dialect;
mod installer;
mod protocol;
#[cfg(unix)]
mod server;
mod titles;

pub use installer::{InstallError, Integration};
pub use protocol::{Incoming, parse, render};
#[cfg(unix)]
pub use server::{AgentServer, Observer};
