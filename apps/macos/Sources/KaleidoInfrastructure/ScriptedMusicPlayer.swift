import AppKit
import KaleidoCore
import KaleidoPorts

/// Listens to the players' own broadcasts and controls them with AppleScript.
@MainActor
final class ScriptedMusicPlayer: MusicPlayer {
    private enum App: String, CaseIterable {
        case spotify = "com.spotify.client"
        case music = "com.apple.Music"
    }

    /// Called when the song or its state changes.
    var onChange: ((MediaReading?) -> Void)?
    private var reading: MediaReading? { didSet { onChange?(reading) } }
    private var observers: [any NSObjectProtocol] = []

    /// Starts listening; needs no permission until a command is sent.
    init() {
        for (app, name) in [(App.music, "com.apple.Music.playerInfo"), (.spotify, "com.spotify.client.PlaybackStateChanged")] {
            observers.append(
                DistributedNotificationCenter.default().addObserver(forName: .init(name), object: nil, queue: .main) { [weak self] note in
                    let info = note.userInfo ?? [:]
                    let state = info["Player State"] as? String
                    let next = MediaReading(
                        appId: app.rawValue, title: info["Name"] as? String ?? "", artist: info["Artist"] as? String ?? "",
                        isPlaying: state == "Playing",
                        duration: ((info["Total Time"] ?? info["Duration"]) as? Double ?? 0) / 1000,
                        position: info["Playback Position"] as? Double ?? 0,
                        measuredAt: Date.now.timeIntervalSince1970)
                    MainActor.assumeIsolated { self?.reading = state == "Stopped" ? nil : next }
                })
        }
        observers.append(
            NSWorkspace.shared.notificationCenter.addObserver(forName: NSWorkspace.didTerminateApplicationNotification, object: nil, queue: .main) {
                [weak self] note in
                let id = (note.userInfo?[NSWorkspace.applicationUserInfoKey] as? NSRunningApplication)?.bundleIdentifier
                MainActor.assumeIsolated {
                    if let self, self.reading?.appId == id { self.reading = nil }
                }
            })
    }

    /// Runs a command on the active player, or opens one to play.
    func send(_ command: PlayerCommand) async throws {
        guard let app = reading.flatMap({ App(rawValue: $0.appId) }) ?? runningApp ?? defaultApp(for: command) else { throw PlayerError.noPlayer }
        let verb =
            switch command {
            case .play: "play"
            case .pause: "pause"
            case .next: "next track"
            case .previous: "previous track"
            case .seek(let seconds): "set player position to \(Int(max(0, seconds)))"
            }
        try await OSAScript.run(["-e", "tell application id \"\(app.rawValue)\" to \(verb)"])
        if case .seek(let seconds) = command { reading = reading?.with(isPlaying: reading?.isPlaying ?? false, position: seconds) }
    }

    /// Cover of the current song. Never triggers a permission prompt.
    func artwork(for media: MediaReading) async -> Data? {
        guard let app = App(rawValue: media.appId), await OSAScript.isAllowed(app.rawValue) else { return nil }
        let target = "tell application id \"\(app.rawValue)\" to get "
        switch app {
        case .spotify:
            let address = try? await OSAScript.run(["-e", target + "artwork url of current track"])
            guard let url = address.flatMap(URL.init(string:)), url.scheme == "https" else { return nil }
            return try? await URLSession.shared.data(from: url).0
        case .music:
            guard let text = try? await OSAScript.run(["-e", target + "raw data of artwork 1 of current track"]) else { return nil }
            return Self.decodeAppleScriptData(text)
        }
    }

    /// AppleScript prints binary values as «data TYPEhex…».
    nonisolated static func decodeAppleScriptData(_ text: String) -> Data? {
        guard text.hasPrefix("«data "), text.hasSuffix("»") else { return nil }
        let hex = Array(text.dropFirst(10).dropLast().utf8)
        guard hex.count.isMultiple(of: 2), !hex.isEmpty else { return nil }
        var data = Data(capacity: hex.count / 2)
        for index in stride(from: 0, to: hex.count, by: 2) {
            guard let high = Character(UnicodeScalar(hex[index])).hexDigitValue, let low = Character(UnicodeScalar(hex[index + 1])).hexDigitValue
            else { return nil }
            data.append(UInt8(high << 4 | low))
        }
        return data
    }

    private var runningApp: App? {
        App.allCases.first { !NSRunningApplication.runningApplications(withBundleIdentifier: $0.rawValue).isEmpty }
    }

    /// Only an explicit "play" may launch a player.
    private func defaultApp(for command: PlayerCommand) -> App? {
        guard case .play = command else { return nil }
        return App.allCases.first { NSWorkspace.shared.urlForApplication(withBundleIdentifier: $0.rawValue) != nil }
    }
}
