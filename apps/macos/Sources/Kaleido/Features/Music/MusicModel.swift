import AppKit
import KaleidoCore
import KaleidoPorts
import Observation

/// What is playing on this Mac and the controls for it.
@Observable
final class MusicModel {
    @ObservationIgnored private let core: KaleidoCore
    @ObservationIgnored private let player: any MusicPlayer
    /// Current song or video, if any.
    private(set) var media: NowPlaying?
    /// Cover of the current song, when the player offers one.
    private(set) var cover: NSImage?
    /// Why the last command failed.
    private(set) var problem: String?

    /// Follows `player` for as long as the model lives.
    init(core: KaleidoCore, player: any MusicPlayer) {
        self.core = core
        self.player = player
        player.onChange = { [weak self] in self?.update($0) }
    }

    /// True while something is sounding.
    var isPlaying: Bool { media?.reading.isPlaying ?? false }

    /// Name of the app that plays.
    var appName: String {
        guard let id = media?.reading.appId, let url = NSWorkspace.shared.urlForApplication(withBundleIdentifier: id) else { return "" }
        return FileManager.default.displayName(atPath: url.path)
    }

    /// Current position in seconds.
    func position(at date: Date) -> TimeInterval {
        media.map { mediaPosition(media: $0, unixSeconds: date.timeIntervalSince1970) } ?? 0
    }

    /// Sends a command; returns false and sets `problem` when it fails.
    @discardableResult
    func send(_ command: PlayerCommand) async -> Bool {
        do {
            try await SystemPrompt.during { try await player.send(command) }
            problem = nil
            return true
        } catch PlayerError.notAllowed {
            problem = String(localized: "Allow music control in Settings, Privacy, Automation.")
        } catch PlayerError.noPlayer {
            problem = String(localized: "Open a player first.")
        } catch {
            problem = String(localized: "The player did not respond.")
        }
        return false
    }

    private func update(_ reading: MediaReading?) {
        let next = core.recordMedia(reading: reading)
        let changed = next?.reading.title != media?.reading.title || next?.reading.appId != media?.reading.appId
        media = next
        guard changed else { return }
        (cover, problem) = (nil, nil)
        guard let next else { return }
        Task {
            let image = await player.artwork(for: next.reading).flatMap(NSImage.init(data:))
            if next.reading.title == media?.reading.title { cover = image }
        }
    }
}
