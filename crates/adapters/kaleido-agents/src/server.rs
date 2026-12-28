//! Local server that hook processes talk to. One task per connection.
use crate::{dialect::translate, protocol::{Incoming, parse, render}, titles::title, transport::{Listener, Stream, greet}};
use jiff::Timestamp;
use std::{collections::HashMap, io::{self, ErrorKind}, path::Path, sync::{Arc, Mutex, MutexGuard, PoisonError}, time::Duration};
use tokio::{io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader}, runtime::{Builder, Runtime}, sync::oneshot, time::{sleep, timeout}};
use kaleido_application::{AgentDesk, Closing};
use kaleido_domain::{AgentAsk, AgentDecision, AgentKind, AgentSession};

const MAX_PAYLOAD: usize = 8 * 1024 * 1024;
const READ_TIMEOUT: Duration = Duration::from_secs(5);
const ANSWER_TIMEOUT: Duration = Duration::from_secs(280);

/// Called from any thread after sessions or requests change.
pub type Observer = Arc<dyn Fn() + Send + Sync>;

#[derive(Default)]
struct Shared {
    desk: AgentDesk,
    waiting: HashMap<u64, oneshot::Sender<AgentDecision>>,
}

/// Receives hook connections until it is dropped.
pub struct AgentServer {
    shared: Arc<Mutex<Shared>>,
    _runtime: Runtime,
}

impl AgentServer {
    /// Listens on `socket`, reachable only by this user. Fails if another instance already does.
    pub fn start(socket: &Path, observer: Observer) -> io::Result<Self> {
        let runtime = Builder::new_multi_thread().worker_threads(2).thread_name("agents").enable_all().build()?;
        let mut listener = {
            let _context = runtime.enter();
            Listener::open(socket)?
        };
        let shared = Arc::new(Mutex::new(Shared::default()));
        let state = shared.clone();
        runtime.spawn(async move {
            let key = listener.key();
            loop {
                let Ok(stream) = listener.accept().await else {
                    // Out of resources for now: hooks fall back to their own prompt meanwhile.
                    sleep(Duration::from_millis(100)).await;
                    continue;
                };
                let (state, observer, key) = (state.clone(), observer.clone(), key.clone());
                tokio::spawn(async move { drop(serve(stream, &key, &state, &observer).await) });
            }
        });
        Ok(Self { shared, _runtime: runtime })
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
async fn receive(reader: &mut BufReader<Stream>) -> io::Result<(AgentKind, Vec<u8>)> {
    let mut header = String::new();
    (&mut *reader).take(64).read_line(&mut header).await?;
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
    reader.read_exact(&mut bytes).await?;
    Ok((kind, bytes))
}

async fn serve(mut stream: Stream, key: &str, shared: &Mutex<Shared>, observer: &Observer) -> io::Result<()> {
    timeout(READ_TIMEOUT, greet(&mut stream, key)).await??;
    let mut reader = BufReader::new(stream);
    let (kind, bytes) = timeout(READ_TIMEOUT, receive(&mut reader)).await??;
    let payload = translate(kind, serde_json::from_slice(&bytes)?);

    match parse(kind, &payload, title(kind, &payload)) {
        None => Ok(()),
        Some(Incoming::Event(event)) => {
            lock(shared).desk.record(event, Timestamp::now());
            observer();
            Ok(())
        }
        Some(Incoming::Ask(ask)) => {
            let (sender, receiver) = oneshot::channel();
            let id = {
                let mut shared = lock(shared);
                let id = shared.desk.open(ask, Timestamp::now());
                shared.waiting.insert(id, sender);
                id
            };
            observer();
            let mut stream = reader.into_inner();
            let (decision, closing) = tokio::select! {
                decision = receiver => (decision.ok(), Closing::Settled),
                // The hook process disappeared, for example after an answer in the terminal.
                _ = stream.read_u8() => (None, Closing::Settled),
                () = sleep(ANSWER_TIMEOUT) => (None, Closing::LeftToTerminal),
            };
            {
                let mut shared = lock(shared);
                shared.waiting.remove(&id);
                shared.desk.close(id, closing, Timestamp::now());
            }
            observer();
            match decision.and_then(|decision| render(kind, &payload, &decision)) {
                Some(answer) => stream.write_all(answer.to_string().as_bytes()).await,
                None => Ok(()),
            }
        }
    }
}
