import AppKit
import KaleidoCore
import KaleidoPorts
import Observation

/// What is playing on this Mac and the controls for it.
@Observable
final class MusicModel {
    @ObservationIgnored private let core: KaleidoCore
    @ObservationIgnored private let player: any MusicPlayer
    @ObservationIgnored private let artwork: any ArtworkSource
    /// Current song or video, if any.
    private(set) var media: NowPlaying?
    /// Cover of the current song or picture of the video, when there is one.
    private(set) var cover: NSImage?
    /// Whether the picture can be read.
    private(set) var coverAccess = ArtworkAccess.unavailable
    /// Why the last command failed.
    private(set) var problem: String?

    /// Follows `player` for as long as the model lives.
    init(core: KaleidoCore, player: any MusicPlayer, artwork: any ArtworkSource) {
        (self.core, self.player, self.artwork) = (core, player, artwork)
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
        let changed = !isSame(next?.reading, media?.reading)
        media = next
        guard changed else { return }
        (cover, problem) = (nil, nil)
        coverAccess = .unavailable
        if let next { Task { await findCover(of: next.reading) } }
    }

    /// Lets Kaleido read the picture: asks the user, or opens System Settings if they said no before.
    func allowCover() async {
        guard let reading = media?.reading else { return }
        if coverAccess == .denied { return SystemSettings.open(.automation) }
        _ = await SystemPrompt.during { await artwork.requestAccess(to: reading.appId) }
        await findCover(of: reading)
    }

    private func findCover(of reading: MediaReading) async {
        let access = await artwork.access(to: reading.appId)
        let image = access == .granted ? await artwork.artwork(for: reading).flatMap(NSImage.init(data:)) : nil
        if isSame(reading, media?.reading) { (cover, coverAccess) = (image, access) }
    }

    private func isSame(_ one: MediaReading?, _ other: MediaReading?) -> Bool {
        one?.title == other?.title && one?.artist == other?.artist && one?.appId == other?.appId
    }
}
