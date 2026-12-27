import AppKit
import KaleidoCore
import KaleidoPorts

/// Listens to the players' own broadcasts and controls them with AppleScript.
@MainActor
final class ScriptedMusicPlayer: MusicPlayer {
    /// Called when the song or its state changes.
    var onChange: ((MediaReading?) -> Void)?
    private var reading: MediaReading? { didSet { onChange?(reading) } }
    private var observers: [any NSObjectProtocol] = []

    /// Starts listening; needs no permission until a command is sent.
    init() {
        for (app, name) in [(MusicService.appleMusic, "com.apple.Music.playerInfo"), (.spotify, "com.spotify.client.PlaybackStateChanged")] {
            observers.append(
                DistributedNotificationCenter.default().addObserver(forName: .init(name), object: nil, queue: .main) { [weak self] note in
                    let info = note.userInfo ?? [:]
                    let state = info["Player State"] as? String
                    let next = MediaReading(
                        appId: app.bundleId, title: info["Name"] as? String ?? "", artist: info["Artist"] as? String ?? "",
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

    /// Runs a command on the app of a service or the active player, or opens one to play.
    func send(_ command: PlayerCommand, to service: MusicService?) async throws {
        guard let app = service ?? reading.flatMap({ MusicService(bundleId: $0.appId) }) ?? inUse ?? installed(for: command) else {
            throw PlayerError.noPlayer
        }
        guard let verb = Self.verb(for: command, in: app) else { throw PlayerError.refused(by: "Spotify") }
        // Only an explicit "play" may launch a player.
        if case .play = command {} else if !app.isOpen { throw PlayerError.noPlayer }
        guard await app.launch() else { throw PlayerError.noPlayer }
        try await OSAScript.run(["-e", "tell application id \"\(app.bundleId)\" to \(verb)"])
        guard reading?.appId == app.bundleId, case .seek(let seconds) = command else { return }
        reading = reading?.with(isPlaying: reading?.isPlaying ?? false, position: seconds)
    }

    private static func verb(for command: PlayerCommand, in app: MusicService) -> String? {
        switch (command, app) {
        case (.play, _): "play"
        case (.pause, _): "pause"
        case (.next, _): "next track"
        case (.previous, _): "previous track"
        case (.seek(let seconds), _): "set player position to \(Int(max(0, seconds)))"
        case (.shuffle(let on), .spotify): "set shuffling to \(on)"
        case (.shuffle(let on), .appleMusic): "set shuffle enabled to \(on)"
        case (.repeats(let on), .spotify): "set repeating to \(on)"
        case (.repeats(let on), .appleMusic): "set song repeat to \(on ? "all" : "off")"
        case (.favorite, .appleMusic): "set favorited of current track to true"
        case (.favorite, .spotify): nil
        }
    }

    private var inUse: MusicService? {
        let open = [MusicService.spotify, .appleMusic].filter(\.isOpen)
        return open.first(where: \.isActive) ?? open.first
    }

    private func installed(for command: PlayerCommand) -> MusicService? {
        guard case .play = command else { return nil }
        return [.spotify, .appleMusic].first(where: \.isInstalled)
    }
}
