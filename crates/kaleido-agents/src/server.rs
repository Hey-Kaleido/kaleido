//! Local socket that hook processes talk to. One thread per connection.
use crate::{dialect::translate, protocol::{Incoming, parse, render}, titles::title};
use jiff::Timestamp;
use std::{
    collections::HashMap,
    fs,
    io::{self, BufRead, BufReader, ErrorKind, Read, Write},
    os::unix::{fs::PermissionsExt, net::{UnixListener, UnixStream}},
    path::Path,
    sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc::{Receiver, RecvTimeoutError, Sender, channel}},
    thread,
    time::{Duration, Instant},
};
use kaleido_application::{AgentDesk, Closing};
use kaleido_domain::{AgentAsk, AgentDecision, AgentKind, AgentSession};

const MAX_PAYLOAD: usize = 8 * 1024 * 1024;
const ANSWER_TIMEOUT: Duration = Duration::from_secs(280);

/// Called from any thread after sessions or requests change.
pub type Observer = Arc<dyn Fn() + Send + Sync>;

#[derive(Default)]
struct Shared {
    desk: AgentDesk,
    waiting: HashMap<u64, Sender<AgentDecision>>,
}

/// Receives hook connections for as long as the process lives.
pub struct AgentServer {
    shared: Arc<Mutex<Shared>>,
}

impl AgentServer {
    /// Listens on `socket`, readable only by this user. Fails if another instance already does.
    pub fn start(socket: &Path, observer: Observer) -> io::Result<Self> {
        if let Some(folder) = socket.parent() {
            fs::create_dir_all(folder)?;
            fs::set_permissions(folder, fs::Permissions::from_mode(0o700))?;
        }
        if UnixStream::connect(socket).is_ok() {
            return Err(io::Error::new(ErrorKind::AddrInUse, "another Kaleido is already listening"));
        }
        match fs::remove_file(socket) {
            Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        let listener = UnixListener::bind(socket)?;
        fs::set_permissions(socket, fs::Permissions::from_mode(0o600))?;
        let shared = Arc::new(Mutex::new(Shared::default()));
        let state = shared.clone();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (state, observer) = (state.clone(), observer.clone());
                thread::spawn(move || drop(serve(stream, &state, &observer)));
            }
        });
        Ok(Self { shared })
    }

    /// Known sessions, most urgent first.
    pub fn sessions(&self) -> Vec<AgentSession> {
        let mut shared = lock(&self.shared);
        shared.desk.forget_stale(Timestamp::now());
        shared.desk.sessions()
    }

    /// Requests waiting for an answer, oldest first.
    pub fn asks(&self) -> Vec<AgentAsk> {
        lock(&self.shared).desk.asks()
    }

    /// Whether any agent is working.
    pub fn is_working(&self) -> bool {
        lock(&self.shared).desk.is_working()
    }

    /// Answers a request; unknown identifiers are ignored.
    pub fn decide(&self, id: u64, decision: AgentDecision) {
        let closing = if decision == AgentDecision::AskInTerminal { Closing::LeftToTerminal } else { Closing::Settled };
        let mut shared = lock(&self.shared);
        if let Some(sender) = shared.waiting.remove(&id) {
            let _ = sender.send(decision);
        }
        shared.desk.close(id, closing, Timestamp::now());
    }
}

fn lock(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Wire format: "<agent> <length>\n" and that many bytes of JSON.
fn serve(stream: UnixStream, shared: &Mutex<Shared>, observer: &Observer) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut reader = BufReader::new(stream);
    let mut header = String::new();
    reader.by_ref().take(64).read_line(&mut header)?;
    let (name, length) = header.trim().split_once(' ').ok_or(ErrorKind::InvalidData)?;
    let kind = match name {
        "claude" => AgentKind::ClaudeCode,
        "codex" => AgentKind::Codex,
        "cursor" => AgentKind::Cursor,
        "antigravity" => AgentKind::Antigravity,
        "opencode" => AgentKind::OpenCode,
        _ => return Err(ErrorKind::InvalidData.into()),
    };
    let length = length.parse().ok().filter(|n| *n <= MAX_PAYLOAD).ok_or(ErrorKind::InvalidData)?;
    let mut bytes = vec![0; length];
    reader.read_exact(&mut bytes)?;
    let payload = translate(kind, serde_json::from_slice(&bytes)?);

    match parse(kind, &payload, title(kind, &payload)) {
        None => Ok(()),
        Some(Incoming::Event(event)) => {
            lock(shared).desk.record(event, Timestamp::now());
            observer();
            Ok(())
        }
        Some(Incoming::Ask(ask)) => {
            let (sender, receiver) = channel();
            let id = {
                let mut shared = lock(shared);
                let id = shared.desk.open(ask, Timestamp::now());
                shared.waiting.insert(id, sender);
                id
            };
            observer();
            let mut stream = reader.into_inner();
            let (decision, closing) = match wait(&mut stream, &receiver) {
                Ok(Waited::Decided(decision)) => (Some(decision), Closing::Settled),
                Ok(Waited::Gone) | Err(_) => (None, Closing::Settled),
                Ok(Waited::Expired) => (None, Closing::LeftToTerminal),
            };
            {
                let mut shared = lock(shared);
                shared.waiting.remove(&id);
                shared.desk.close(id, closing, Timestamp::now());
            }
            observer();
            match decision.and_then(|decision| render(kind, &payload, &decision)) {
                Some(answer) => stream.write_all(answer.to_string().as_bytes()),
                None => Ok(()),
            }
        }
    }
}

enum Waited {
    Decided(AgentDecision),
    Gone,
    Expired,
}

/// Ends early when the hook process disappears, for example after a terminal answer.
fn wait(stream: &mut UnixStream, receiver: &Receiver<AgentDecision>) -> io::Result<Waited> {
    stream.set_nonblocking(true)?;
    let deadline = Instant::now() + ANSWER_TIMEOUT;
    let outcome = loop {
        match receiver.recv_timeout(Duration::from_millis(200)) {
            Ok(decision) => break Waited::Decided(decision),
            Err(RecvTimeoutError::Disconnected) => break Waited::Gone,
            Err(RecvTimeoutError::Timeout) => {}
        }
        let gone = match stream.read(&mut [0; 1]) {
            Ok(_) => true,
            Err(error) => error.kind() != ErrorKind::WouldBlock,
        };
        if gone {
            break Waited::Gone;
        }
        if Instant::now() >= deadline {
            break Waited::Expired;
        }
    };
    stream.set_nonblocking(false)?;
    Ok(outcome)
}
