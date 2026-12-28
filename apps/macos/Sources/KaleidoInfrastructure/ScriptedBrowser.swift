import AppKit
import KaleidoCore
import KaleidoPorts

/// Uses browsers through their own scripting. Titles and addresses of tabs are compared here and never kept.
public struct ScriptedBrowser: WebBrowser {
    /// Does nothing until asked.
    public init() {}

    /// Runs one request in the named browser, or in the one in use.
    public func run(_ action: BrowserAction, in browser: Browser?) async throws -> ToolOutcome {
        switch action {
        case .open(let address): try await show("https://" + address, in: browser)
        case .search(let query):
            let words = query.addingPercentEncoding(withAllowedCharacters: .alphanumerics) ?? ""
            try await show("https://www.google.com/search?q=" + words, in: browser)
        case .findTab(let name): try await find(name, in: browser)
        case .copyAddress:
            let address = try await script(action, in: browser)
            guard !address.isEmpty, address != "missing value" else { throw ToolError.failed }
            NSPasteboard.general.clearContents()
            NSPasteboard.general.setString(address, forType: .string)
            return .copied(address)
        default: _ = try await script(action, in: browser)
        }
        return .done
    }

    private func show(_ address: String, in browser: Browser?) async throws {
        guard let url = URL(string: address) else { throw ToolError.failed }
        guard let browser = browser ?? Browser.inUse.first else {
            guard NSWorkspace.shared.open(url) else { throw ToolError.failed }
            return
        }
        guard let app = browser.address else { throw ToolError.notFound(browser.name) }
        do { try await NSWorkspace.shared.open([url], withApplicationAt: app, configuration: .init()) } catch { throw ToolError.failed }
    }

    private func script(_ action: BrowserAction, in browser: Browser?) async throws -> String {
        let opens = action == .newTab || action == .privateWindow
        guard let browser = browser ?? Browser.inUse.first ?? (opens ? Browser.preferred : nil) else { throw ToolError.noBrowser }
        guard browser.address != nil else { throw ToolError.notFound(browser.name) }
        guard opens || browser.isOpen else { throw ToolError.noBrowser }
        guard let body = browser.script(for: action) else { throw ToolError.refused(by: browser.name) }
        return try await tell(browser, body)
    }

    private func find(_ name: String, in browser: Browser?) async throws {
        let open = browser.map { $0.isOpen ? [$0] : [] } ?? Browser.inUse
        guard !open.isEmpty else { throw ToolError.noBrowser }
        let readable = open.filter { $0.tabScript != nil }
        if readable.isEmpty { throw ToolError.refused(by: open[0].name) }
        var problem: (any Error)?
        for browser in readable {
            do {
                let tabs = try await tabs(of: browser)
                guard let index = pickTab(wanted: name, titles: tabs.map(\.title), addresses: tabs.map(\.address)) else { continue }
                let tab = tabs[Int(index)]
                try await tell(browser, browser.bringScript, String(tab.window), String(tab.position))
                return
            } catch { problem = error }
        }
        throw problem ?? ToolError.notFound(name)
    }

    private func tabs(of browser: Browser) async throws -> [Tab] {
        let lines = try await tell(browser, browser.tabScript ?? "").split(separator: "\n")
        return lines.compactMap { line in
            let parts = line.split(separator: "\t", maxSplits: 3, omittingEmptySubsequences: false)
            guard parts.count == 4, let window = Int(parts[0]), let position = Int(parts[1]) else { return nil }
            return Tab(window: window, position: position, title: String(parts[3]), address: String(parts[2]))
        }
    }

    @discardableResult
    private func tell(_ browser: Browser, _ body: String, _ arguments: String...) async throws -> String {
        do {
            return try await OSAScript.run(["-e", browser.wrap(body)] + arguments)
        } catch PlayerError.notAllowed { throw ToolError.notAllowed } catch { throw ToolError.failed }
    }
}

private struct Tab {
    let window: Int
    let position: Int
    let title: String
    let address: String
}

extension Browser {
    private static let all = [Self.safari, .chrome, .edge, .brave, .vivaldi, .firefox]

    private var bundleId: String {
        switch self {
        case .safari: "com.apple.Safari"
        case .chrome: "com.google.Chrome"
        case .edge: "com.microsoft.edgemac"
        case .brave: "com.brave.Browser"
        case .vivaldi: "com.vivaldi.Vivaldi"
        case .firefox: "org.mozilla.firefox"
        }
    }

    fileprivate var name: String {
        switch self {
        case .safari: "Safari"
        case .chrome: "Google Chrome"
        case .edge: "Microsoft Edge"
        case .brave: "Brave"
        case .vivaldi: "Vivaldi"
        case .firefox: "Firefox"
        }
    }

    fileprivate var address: URL? { NSWorkspace.shared.urlForApplication(withBundleIdentifier: bundleId) }
    fileprivate var isOpen: Bool { !NSRunningApplication.runningApplications(withBundleIdentifier: bundleId).isEmpty }

    /// Open browsers, the one whose window is closest to the front first.
    fileprivate static var inUse: [Self] {
        let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] ?? []
        let owners = windows.compactMap { $0[kCGWindowOwnerPID as String] as? pid_t }
        func depth(_ browser: Self) -> Int {
            let ids = NSRunningApplication.runningApplications(withBundleIdentifier: browser.bundleId).map(\.processIdentifier)
            return owners.firstIndex(where: ids.contains) ?? .max
        }
        return all.filter(\.isOpen).map { ($0, depth($0)) }.sorted { $0.1 < $1.1 }.map(\.0)
    }

    /// The user's default browser, when Kaleido knows it.
    fileprivate static var preferred: Self? {
        let id = URL(string: "https://heykaleido.com").flatMap(NSWorkspace.shared.urlForApplication(toOpen:)).flatMap(Bundle.init(url:))?
            .bundleIdentifier
        return all.first { $0.bundleId == id }
    }

    /// Makes a whole script; what the user says only travels as arguments.
    fileprivate func wrap(_ body: String) -> String { "on run argv\ntell application id \"\(bundleId)\"\n\(body)\nend tell\nend run" }

    /// What does the action, or nil when the browser does not allow it.
    fileprivate func script(for action: BrowserAction) -> String? {
        switch self {
        case .firefox: nil
        case .safari:
            switch action {
            case .newTab:
                "if (count of windows) is 0 then\nmake new document\nelse\ntell front window to set current tab to (make new tab)\nend if\nactivate"
            case .reload: "set URL of current tab of front window to (URL of current tab of front window)"
            case .closeTab: "close current tab of front window"
            case .copyAddress: "return URL of current tab of front window"
            default: nil
            }
        case .chrome, .edge, .brave, .vivaldi:
            switch action {
            case .newTab: "if (count of windows) is 0 then\nmake new window\nelse\ntell front window to make new tab\nend if\nactivate"
            case .privateWindow: "make new window with properties {mode:\"incognito\"}\nactivate"
            case .reload: "reload active tab of front window"
            case .back: "go back active tab of front window"
            case .forward: "go forward active tab of front window"
            case .closeTab: "close active tab of front window"
            case .copyAddress: "return URL of active tab of front window"
            default: nil
            }
        }
    }

    /// Lists every tab as window, position, address and title.
    fileprivate var tabScript: String? {
        guard self != .firefox else { return nil }
        return """
            set found to {}
            repeat with w from 1 to count of windows
                try
                    set theNames to \(self == .safari ? "name" : "title") of tabs of window w
                    set theAddresses to URL of tabs of window w
                    repeat with t from 1 to count of theNames
                        set end of found to (w as text) & character id 9 & t & character id 9 & (item t of theAddresses) & character id 9 & (item t of theNames)
                    end repeat
                end try
            end repeat
            set AppleScript's text item delimiters to linefeed
            return found as text
            """
    }

    /// Shows the tab given by its window and position.
    fileprivate var bringScript: String {
        let choose =
            self == .safari
            ? "set current tab of aWindow to tab ((item 2 of argv) as integer) of aWindow"
            : "set active tab index of aWindow to ((item 2 of argv) as integer)"
        return """
            set aWindow to window ((item 1 of argv) as integer)
            \(choose)
            try
                set \(self == .safari ? "miniaturized" : "minimized") of aWindow to false
            end try
            set index of aWindow to 1
            activate
            """
    }
}
