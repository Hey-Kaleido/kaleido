import AppKit
import KaleidoCore
import KaleidoPorts
import UniformTypeIdentifiers

/// Finds installed apps. Which one the user means is decided by the shared core.
enum MacApps {
    private static let folders = [
        "/Applications", "/System/Applications", "/System/Applications/Utilities", "/Applications/Utilities", NSHomeDirectory() + "/Applications",
    ]
    private static let players = ["com.spotify.client", "com.apple.Music"]

    /// The app to open, or every one that fits when the name is not enough.
    static func find(_ name: String, role: AppRole?) throws -> [AppChoice] {
        let apps = folders.flatMap { folder in
            let found = try? FileManager.default.contentsOfDirectory(at: URL(filePath: folder), includingPropertiesForKeys: nil)
            return (found ?? []).filter { $0.pathExtension == "app" }
        }
        switch matchApp(wanted: name, role: role, apps: apps.map(names)) {
        case .app(let index): return [choice(apps[Int(index)])]
        case .default(let role):
            guard let app = preferred(for: role) else { throw ToolError.notFound(name) }
            return [choice(app)]
        case .several(let indexes): return indexes.map { choice(apps[Int($0)]) }
        case .nothing: throw ToolError.notFound(name)
        }
    }

    /// The open app that the name or its kind refers to.
    @MainActor
    static func running(_ name: String, role: AppRole?) throws -> NSRunningApplication {
        let apps = NSWorkspace.shared.runningApplications.filter { $0.activationPolicy == .regular }
        let known = apps.map { app in [app.localizedName, app.bundleURL?.deletingPathExtension().lastPathComponent].compactMap(\.self) }
        let found: NSRunningApplication? =
            switch matchApp(wanted: name, role: role, apps: known) {
            case .app(let index): apps[Int(index)]
            case .default(let role): apps.first { $0.bundleURL?.standardizedFileURL == preferred(for: role)?.standardizedFileURL }
            // Closing the wrong app could lose work, so a doubt closes nothing.
            case .several, .nothing: nil
            }
        guard let found else { throw ToolError.notFound(name) }
        return found
    }

    /// The app the user chose in macOS for this, or the one that comes with it.
    private static func preferred(for role: AppRole) -> URL? {
        let workspace = NSWorkspace.shared
        func handler(_ address: String) -> URL? { URL(string: address).flatMap(workspace.urlForApplication(toOpen:)) }
        func app(_ id: String) -> URL? { workspace.urlForApplication(withBundleIdentifier: id) }
        return switch role {
        case .browser: handler("https://example.com")
        case .mail: handler("mailto:") ?? app("com.apple.mail")
        case .calendar: handler("webcal://example.com") ?? app("com.apple.iCal")
        case .terminal: workspace.urlForApplication(toOpen: .unixExecutable) ?? app("com.apple.Terminal")
        case .music:
            players.first { id in workspace.runningApplications.contains { $0.bundleIdentifier == id } }.flatMap(app)
                ?? players.lazy.compactMap(app).first
        case .notes: app("com.apple.Notes")
        case .files: app("com.apple.finder")
        case .messages: app("com.apple.MobileSMS")
        case .maps: app("com.apple.Maps")
        case .photos: app("com.apple.Photos")
        case .reminders: app("com.apple.reminders")
        case .calculator: app("com.apple.calculator")
        case .systemSettings: app("com.apple.systempreferences")
        case .store: app("com.apple.AppStore")
        }
    }

    private static func names(of app: URL) -> [String] {
        // The name on screen follows the user's language; the one on disk is English.
        [FileManager.default.displayName(atPath: app.path).replacing(/\.app$/, with: ""), app.deletingPathExtension().lastPathComponent]
    }

    private static func choice(_ app: URL) -> AppChoice { AppChoice(name: names(of: app)[0], url: app) }
}
