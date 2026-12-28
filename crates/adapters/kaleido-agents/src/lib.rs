//! Connects coding agents to Kaleido through their official hooks.
mod dialect;
mod installer;
mod protocol;
mod server;
mod titles;
mod transport;

pub use installer::{InstallError, Integration, System};
pub use protocol::{Incoming, parse, render};
pub use server::{AgentServer, Observer};
pub use transport::connect;
