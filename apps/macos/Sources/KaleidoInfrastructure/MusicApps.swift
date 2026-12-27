import AppKit
import KaleidoCore

extension MusicService {
    /// How macOS knows its app.
    var bundleId: String {
        switch self {
        case .spotify: "com.spotify.client"
        case .appleMusic: "com.apple.Music"
        }
    }

    /// The service whose app this is.
    init?(bundleId: String) {
        guard let service = [Self.spotify, .appleMusic].first(where: { $0.bundleId == bundleId }) else { return nil }
        self = service
    }

    private var open: NSRunningApplication? { NSRunningApplication.runningApplications(withBundleIdentifier: bundleId).first }
    private var address: URL? { NSWorkspace.shared.urlForApplication(withBundleIdentifier: bundleId) }

    /// Whether its app is on this Mac.
    var isInstalled: Bool { address != nil }
    /// Whether its app is running.
    var isOpen: Bool { open != nil }
    /// Whether its app is the one in use.
    var isActive: Bool { open?.isActive ?? false }

    /// Waits until its app listens, opening it out of sight when it is closed. Returns false when it cannot.
    func launch() async -> Bool {
        var app = open
        if app == nil, let address {
            let quietly = NSWorkspace.OpenConfiguration()
            (quietly.activates, quietly.hides) = (false, true)
            app = try? await NSWorkspace.shared.openApplication(at: address, configuration: quietly)
        }
        guard let app else { return false }
        for _ in 0..<40 where !app.isFinishedLaunching { try? await Task.sleep(for: .milliseconds(250)) }
        // The player starts a moment after the app does.
        if let age = app.launchDate.map({ Date.now.timeIntervalSince($0) }), age < 4 { try? await Task.sleep(for: .seconds(4 - max(0, age))) }
        return true
    }
}
