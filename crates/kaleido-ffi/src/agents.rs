//! Agent bridge exposed to the native apps.
use std::{path::Path, sync::Arc};
use kaleido_agents::{AgentServer, InstallError, Integration};
use kaleido_domain::{AgentAsk, AgentDecision, AgentKind, AgentSession};

/// Why the bridge could not do what was asked.
#[derive(Debug, thiserror::Error, uniffi::Error)]
#[uniffi(flat_error)]
pub enum BridgeError {
    /// The socket could not be opened.
    #[error("{0}")]
    Io(#[from] std::io::Error),
    /// A configuration could not be changed.
    #[error("{0}")]
    Install(#[from] InstallError),
}

/// Called from background threads whenever sessions or requests change.
#[uniffi::export(foreign)]
pub trait AgentObserver: Send + Sync {
    /// Read the bridge again.
    fn agents_changed(&self);
}

/// Listens to agents and answers them.
#[derive(uniffi::Object)]
pub struct AgentBridge {
    server: AgentServer,
}

#[uniffi::export]
impl AgentBridge {
    /// Starts listening on `socket`.
    #[uniffi::constructor]
    pub fn new(socket: String, observer: Arc<dyn AgentObserver>) -> Result<Self, BridgeError> {
        let server = AgentServer::start(Path::new(&socket), Arc::new(move || observer.agents_changed()))?;
        Ok(Self { server })
    }

    /// Known sessions, most urgent first.
    pub fn sessions(&self) -> Vec<AgentSession> {
        self.server.sessions()
    }

    /// Requests waiting for an answer, oldest first.
    pub fn asks(&self) -> Vec<AgentAsk> {
        self.server.asks()
    }

    /// Whether any agent is working.
    pub fn is_working(&self) -> bool {
        self.server.is_working()
    }

    /// Answers a request.
    pub fn decide(&self, id: u64, decision: AgentDecision) {
        self.server.decide(id, decision);
    }
}

/// Connects or disconnects one agent.
#[derive(uniffi::Object)]
pub struct AgentIntegration(Integration);

#[uniffi::export]
impl AgentIntegration {
    /// Locates the agent under the `home` folder.
    #[uniffi::constructor]
    pub fn new(kind: AgentKind, home: String) -> Self {
        Self(Integration::new(kind, Path::new(&home)))
    }

    /// Whether the agent is present on this computer.
    pub fn is_available(&self) -> bool {
        self.0.is_available()
    }

    /// Whether Kaleido's hooks are present.
    pub fn is_installed(&self) -> bool {
        self.0.is_installed()
    }

    /// Whether the agent will run the hooks; Codex needs the user to review them first.
    pub fn is_trusted(&self) -> bool {
        self.0.is_trusted()
    }

    /// Adds hooks that run the `hook` executable.
    pub fn install(&self, hook: String) -> Result<(), BridgeError> {
        Ok(self.0.install(Path::new(&hook))?)
    }

    /// Removes the hooks.
    pub fn uninstall(&self) -> Result<(), BridgeError> {
        Ok(self.0.uninstall()?)
    }
}
