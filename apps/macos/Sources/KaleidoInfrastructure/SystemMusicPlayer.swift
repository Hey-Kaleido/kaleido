import Foundation
import KaleidoCore
import KaleidoPorts

/// Follows whatever the system says is playing, web videos included.
///
/// The system service is private, so the players' own scripting takes over if a macOS update removes it.
@MainActor
public final class SystemMusicPlayer: MusicPlayer {
    /// Called when the media or its state changes.
    public var onChange: ((MediaReading?) -> Void)?
    private let scripted = ScriptedMusicPlayer()
    private var systemReading: MediaReading?
    private var reading: MediaReading?
    private var isAvailable = false
    private var watcher: Task<Void, Never>?
    private static let script = String(decoding: PackageResources.now_playing_js, as: UTF8.self)

    /// Starts following; needs no permission.
    public init() {
        scripted.onChange = { [weak self] _ in self?.publish() }
        watcher = Task { [weak self] in
            var served = true
            while served, !Task.isCancelled {
                served = await Self.follow { self?.received($0) }
                self?.isAvailable = false
                self?.systemReading = nil
                self?.publish()
                try? await Task.sleep(for: .seconds(5))
            }
        }
    }

    /// Controls the active media, or opens a player when there is none.
    public func send(_ command: PlayerCommand, to service: MusicService?) async throws {
        let active = activeReading
        let playing = active.flatMap { MusicService(bundleId: $0.appId) }
        let matchesSystem = isAvailable && systemReading != nil && active?.appId == systemReading?.appId
        guard matchesSystem, let current = active, service == nil || service == playing, let (words, next) = request(command, about: current) else {
            return try await scripted.send(command, to: service ?? playing)
        }
        try await OSAScript.run(["-l", "JavaScript", "-e", Self.script, "send"] + words)
        // The next reading takes up to a second; show the expected result meanwhile.
        if let next, reading == current { onChange?(next) }
    }

    /// Words for the system service and the expected result, or nil when only the app itself can do it.
    private func request(_ command: PlayerCommand, about current: MediaReading) -> ([String], MediaReading?)? {
        switch command {
        case .play: (["play"], current.with(isPlaying: true, position: position(of: current)))
        case .pause: (["pause"], current.with(isPlaying: false, position: position(of: current)))
        case .next: (["next"], nil)
        case .previous: (["previous"], nil)
        case .seek(let seconds): (["seek", String(max(0, seconds))], current.with(isPlaying: current.isPlaying, position: max(0, seconds)))
        case .shuffle, .repeats, .favorite: nil
        }
    }

    private func position(of media: MediaReading) -> TimeInterval {
        media.isPlaying ? media.position + Date.now.timeIntervalSince1970 - media.measuredAt : media.position
    }

    private var activeReading: MediaReading? {
        var byApp: [String: MediaReading] = [:]
        for item in scripted.activeReadings { byApp[item.appId] = item }
        if let system = systemReading {
            if let existing = byApp[system.appId] {
                if system.measuredAt > existing.measuredAt { byApp[system.appId] = system }
            } else {
                byApp[system.appId] = system
            }
        }
        return pickMedia(readings: Array(byApp.values))?.reading
    }

    private func received(_ next: MediaReading?) {
        isAvailable = true
        systemReading = next
        if let next { scripted.seed(next) }
        publish()
    }

    private func publish() {
        let next = activeReading
        guard next != reading else { return }
        reading = next
        onChange?(next)
    }

    /// Reads until the helper ends. Returns false when it never worked.
    private static func follow(_ report: (MediaReading?) -> Void) async -> Bool {
        let process = Process(), output = Pipe()
        process.executableURL = URL(filePath: "/usr/bin/osascript")
        process.arguments = ["-l", "JavaScript", "-e", script]
        process.standardOutput = output
        process.standardError = FileHandle.nullDevice
        guard (try? process.run()) != nil else { return false }
        defer { process.terminate() }
        var served = false
        do {
            for try await line in output.fileHandleForReading.bytes.lines {
                let wire = try JSONDecoder().decode(Wire?.self, from: Data(line.utf8))
                served = true
                report(wire?.reading)
            }
        } catch {
            return served
        }
        return served
    }
}

private struct Wire: Decodable {
    let app: String
    let title: String
    let artist: String
    let isPlaying: Bool
    let duration: Double
    let position: Double
    let measuredAt: Double?

    var reading: MediaReading {
        MediaReading(
            appId: app, title: title, artist: artist, isPlaying: isPlaying, duration: duration, position: position,
            measuredAt: measuredAt ?? Date.now.timeIntervalSince1970)
    }
}
