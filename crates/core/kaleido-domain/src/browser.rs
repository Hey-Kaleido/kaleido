//! What Kaleido does inside a web browser.
use serde::Deserialize;

/// A browser that people name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Browser {
    /// Safari.
    Safari,
    /// Google Chrome.
    Chrome,
    /// Microsoft Edge.
    Edge,
    /// Brave.
    Brave,
    /// Vivaldi.
    Vivaldi,
    /// Firefox, which only opens addresses.
    Firefox,
}

impl Browser {
    /// Every browser with the way people call it.
    pub const NAMES: [(&'static str, Self); 11] = [
        ("safari", Self::Safari), ("google chrome", Self::Chrome), ("chrome", Self::Chrome), ("microsoft edge", Self::Edge), ("edge", Self::Edge),
        ("brave browser", Self::Brave), ("brave", Self::Brave), ("vivaldi", Self::Vivaldi), ("mozilla firefox", Self::Firefox), ("firefox", Self::Firefox),
        ("mozilla", Self::Firefox),
    ];

    /// The browser with exactly this name, in lower case.
    pub fn named(name: &str) -> Option<Self> {
        Self::NAMES.iter().find(|(known, _)| *known == name).map(|(_, browser)| *browser)
    }
}

/// Something to do in a browser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrowserAction {
    /// Open an empty tab.
    NewTab,
    /// Open a window that keeps no history.
    PrivateWindow,
    /// Load the page again.
    Reload,
    /// Go to the page before.
    Back,
    /// Go to the page after.
    Forward,
    /// Close the tab in front.
    CloseTab,
    /// Copy the address of the page in front.
    CopyAddress,
    /// Bring an open tab to the front.
    FindTab {
        /// Part of its title or its address.
        name: String,
    },
    /// Open a website.
    Open {
        /// Address without a scheme.
        address: String,
    },
    /// Look something up on the web.
    Search {
        /// What to look for.
        query: String,
    },
}

impl BrowserAction {
    /// Closing a tab may lose what was written in it.
    pub fn needs_confirmation(&self) -> bool {
        matches!(self, Self::CloseTab)
    }
}

/// Index of the open tab the user means. Each one comes as its title and its address.
pub fn pick_tab(wanted: &str, tabs: &[(String, String)]) -> Option<u32> {
    let titles: Vec<_> = tabs.iter().map(|(title, _)| title.clone()).collect();
    let hosts: Vec<_> = tabs.iter().map(|(_, address)| host(address)).collect();
    crate::pick_title(wanted, &hosts).or_else(|| crate::pick_title(wanted, &titles))
}

fn host(address: &str) -> String {
    let host = address.split_once("://").map_or(address, |(_, rest)| rest).split(['/', '?', '#']).next().unwrap_or_default();
    host.strip_prefix("www.").unwrap_or(host).replace('.', " ")
}
