//! Windows and the pointer, through X11. On Wayland it only sees the apps that still use X11.
use std::sync::OnceLock;
use x11rb::{
    connection::Connection,
    errors::ReplyError,
    protocol::{screensaver::ConnectionExt as _, xproto::{Atom, AtomEnum, ClientMessageEvent, ConnectionExt as _, EventMask, MOTION_NOTIFY_EVENT, Window}, xtest::ConnectionExt as _},
    rust_connection::RustConnection,
};

/// A connection with the X server.
pub struct Screen {
    server: RustConnection,
    root: Window,
}

/// An open window.
pub struct Seen {
    /// Its number.
    pub window: Window,
    /// The class its program gives to every window.
    pub class: String,
    /// The process that opened it; zero when it does not say.
    pub process: u32,
}

type Reply<T> = Result<T, ReplyError>;

/// The one of the session. None without an X server.
pub fn screen() -> Option<&'static Screen> {
    static SCREEN: OnceLock<Option<Screen>> = OnceLock::new();
    SCREEN.get_or_init(|| {
        let (server, index) = x11rb::connect(None).ok()?;
        let root = server.setup().roots.get(index)?.root;
        Some(Screen { server, root })
    }).as_ref()
}

impl Screen {
    fn atom(&self, name: &str) -> Reply<Atom> {
        Ok(self.server.intern_atom(false, name.as_bytes())?.reply()?.atom)
    }

    fn numbers(&self, window: Window, name: &str) -> Reply<Vec<u32>> {
        let answer = self.server.get_property(false, window, self.atom(name)?, AtomEnum::ANY, 0, 4096)?.reply()?;
        Ok(answer.value32().map(Iterator::collect).unwrap_or_default())
    }

    fn class(&self, window: Window) -> Reply<String> {
        let answer = self.server.get_property(false, window, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 256)?.reply()?;
        // Two texts that end in zero: the instance and the class.
        let texts: Vec<_> = answer.value.split(|byte| *byte == 0).filter(|text| !text.is_empty()).collect();
        Ok(texts.last().map(|text| String::from_utf8_lossy(text).into_owned()).unwrap_or_default())
    }

    /// The windows the window manager lists, without the ones that ask not to be there.
    pub fn windows(&self) -> Vec<Seen> {
        let hidden = self.atom("_NET_WM_STATE_SKIP_TASKBAR").unwrap_or_default();
        let one = |window: Window| {
            let is_hidden = self.numbers(window, "_NET_WM_STATE").unwrap_or_default().contains(&hidden);
            let class = self.class(window).ok().filter(|class| !is_hidden && !class.is_empty())?;
            Some(Seen { window, class, process: self.process(window) })
        };
        self.numbers(self.root, "_NET_CLIENT_LIST").unwrap_or_default().into_iter().filter_map(one).collect()
    }

    fn process(&self, window: Window) -> u32 {
        self.numbers(window, "_NET_WM_PID").ok().and_then(|numbers| numbers.first().copied()).unwrap_or_default()
    }

    fn tell(&self, window: Window, message: &str, data: [u32; 5]) -> Reply<()> {
        let event = ClientMessageEvent::new(32, window, self.atom(message)?, data);
        self.server.send_event(false, self.root, EventMask::SUBSTRUCTURE_NOTIFY | EventMask::SUBSTRUCTURE_REDIRECT, event)?;
        Ok(self.server.flush()?)
    }

    /// The same as its close button: the app may ask to save.
    pub fn close(&self, window: Window) -> bool {
        self.tell(window, "_NET_CLOSE_WINDOW", [0, 2, 0, 0, 0]).is_ok()
    }

    /// The window in use.
    pub fn front(&self) -> Option<Window> {
        self.numbers(self.root, "_NET_ACTIVE_WINDOW").ok()?.first().copied().filter(|window| *window != 0)
    }

    /// Gives the keyboard back, unless the user is already somewhere else.
    pub fn bring_front(&self, window: Window) {
        if self.front().is_none_or(|front| self.process(front) == std::process::id()) {
            let _ = self.tell(window, "_NET_ACTIVE_WINDOW", [2, 0, 0, 0, 0]);
        }
    }

    /// Whether the window in use fills the screen.
    pub fn is_covered(&self) -> bool {
        let read = || -> Reply<bool> {
            let full = self.atom("_NET_WM_STATE_FULLSCREEN")?;
            Ok(self.front().map(|window| self.numbers(window, "_NET_WM_STATE")).transpose()?.is_some_and(|states| states.contains(&full)))
        };
        read().unwrap_or_default()
    }

    /// Time since the last key or movement.
    pub fn seconds_since_input(&self) -> Option<f64> {
        let answer = self.server.screensaver_query_info(self.root).ok()?.reply().ok()?;
        Some(f64::from(answer.ms_since_user_input) / 1000.0)
    }

    /// Moves the pointer one pixel and back, as a mouse would.
    pub fn nudge(&self) {
        // One means that the movement starts where the pointer is.
        let step = |x| self.server.xtest_fake_input(MOTION_NOTIFY_EVENT, 1, 0, x11rb::NONE, x, 0, 0).map(drop);
        let _ = step(1).and_then(|()| step(-1));
        let _ = self.server.flush();
    }
}
