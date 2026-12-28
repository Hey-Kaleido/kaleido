@preconcurrency import AVFoundation
import KaleidoCore
import KaleidoPorts
import Synchronization

/// Speaks with a natural voice once the user downloads one, and with the voices of macOS otherwise.
@MainActor
public final class NaturalVoiceOutput: VoiceOutput, VoiceLibrary {
    private struct Entry {
        let pack: NaturalVoicePack
        let voice: NaturalVoice
    }

    private static let prefix = "kaleido"
    private let system: any VoiceOutput
    private let library: [Entry]
    private var player: SamplePlayer?
    private var turn = 0

    /// `system` covers the languages no natural voice knows. The files live in `folder`.
    public init(system: any VoiceOutput, folder: URL = .applicationSupportDirectory.appending(path: "Kaleido/Voice")) {
        self.system = system
        library = naturalVoicePacks().map { Entry(pack: $0, voice: NaturalVoice(id: $0.id, folder: folder.path)) }
    }

    /// Whether the speakers are off.
    public var isMuted: Bool { system.isMuted }

    /// Natural voices first, when installed.
    public var voices: [VoiceChoice] {
        let ready = library.filter { $0.voice.isReady() }
        let natural = ready.flatMap { entry in
            zip(entry.pack.voices, entry.pack.names).map { voice, name in
                VoiceChoice(
                    id: "\(Self.prefix)/\(entry.pack.id)/\(voice)", name: ready.count > 1 ? "\(name) · \(entry.pack.name)" : name, language: "")
            }
        }
        return natural + system.voices
    }

    /// Every natural voice, installed or not.
    public var packs: [VoicePack] {
        library.filter { !$0.pack.isRetired || $0.voice.isReady() }.map { entry in
            VoicePack(
                id: entry.pack.id, name: entry.pack.name, author: entry.pack.author, license: URL(string: entry.pack.licenseUrl),
                languages: entry.pack.languages, size: Int64(entry.pack.size), isInstalled: entry.voice.isReady())
        }
    }

    /// Two letters, or nil when it cannot be told.
    public func language(of text: String) -> String? { system.language(of: text) }

    /// Says a text and returns when it ends or is stopped.
    public func speak(_ text: String, language: String?, voice: String, speed: Double) async {
        stop()
        turn += 1
        let current = turn, language = language ?? self.language(of: text)
        let isNatural = voice.hasPrefix(Self.prefix + "/")
        if isNatural || voice.isEmpty, let language, let (entry, name) = natural(for: voice, language: language) {
            if let samples = try? await entry.voice.say(text: text, language: language, voice: name, speed: Float(speed)) {
                guard current == turn else { return }
                if let player = SamplePlayer(samples, rate: Double(naturalSampleRate())) {
                    self.player = player
                    await player.play()
                    return
                }
            }
            guard current == turn else { return }
        }
        await system.speak(textWithoutReactions(text: text), language: language, voice: isNatural ? "" : voice, speed: speed)
    }

    /// Stops at once.
    public func stop() {
        turn += 1
        player?.stop()
        player = nil
        system.stop()
    }

    /// Downloads a natural voice.
    public func install(_ id: VoicePack.ID, progress: @escaping @MainActor (Double) -> Void) async throws {
        guard let voice = library.first(where: { $0.pack.id == id })?.voice else { return }
        let relay = ProgressRelay(progress)
        do {
            try await withTaskCancellationHandler {
                try await voice.download(listener: relay)
            } onCancel: {
                relay.cancel()
            }
        } catch let failure as VoiceFailure {
            switch failure {
            case .Unreachable, .NotReady: throw VoicePackError.unreachable
            case .Damaged: throw VoicePackError.damaged
            case .NoRoom: throw VoicePackError.noRoom
            case .Cancelled: throw VoicePackError.cancelled
            }
        }
    }

    /// Erases a natural voice.
    public func remove(_ id: VoicePack.ID) throws {
        stop()
        do { try library.first { $0.pack.id == id }?.voice.remove() } catch { throw VoicePackError.noRoom }
    }

    /// The chosen voice when it speaks the language, or else the first installed one that does.
    private func natural(for choice: String, language: String) -> (Entry, String)? {
        let parts = choice.split(separator: "/").map(String.init)
        let ready = library.filter { $0.pack.languages.contains(language) && $0.voice.isReady() }
        if parts.count == 3, let entry = ready.first(where: { $0.pack.id == parts[1] && $0.pack.voices.contains(parts[2]) }) {
            return (entry, parts[2])
        }
        guard let entry = ready.first, let name = entry.pack.voices.first else { return nil }
        return (entry, name)
    }
}

/// Carries progress to the main thread and a cancellation to the download.
private final class ProgressRelay: VoiceDownloadListener {
    private let isCancelled = Mutex(false)
    private let progress: @MainActor (Double) -> Void

    init(_ progress: @escaping @MainActor (Double) -> Void) { self.progress = progress }

    func cancel() { isCancelled.withLock { $0 = true } }

    func voiceProgress(fraction: Double) -> Bool {
        Task { @MainActor [progress] in progress(fraction) }
        return !isCancelled.withLock { $0 }
    }
}

/// Plays samples once.
@MainActor
private final class SamplePlayer {
    private let engine = AVAudioEngine()
    private let node = AVAudioPlayerNode()
    private let buffer: AVAudioPCMBuffer
    private var ending: CheckedContinuation<Void, Never>?

    /// `samples` are mono 32-bit floats. Nil when there is nothing to play.
    init?(_ samples: Data, rate: Double) {
        let count = samples.count / MemoryLayout<Float>.size
        guard count > 0, let format = AVAudioFormat(standardFormatWithSampleRate: rate, channels: 1),
            let buffer = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: AVAudioFrameCount(count)), let channel = buffer.floatChannelData?[0]
        else { return nil }
        buffer.frameLength = AVAudioFrameCount(count)
        _ = samples.copyBytes(to: UnsafeMutableBufferPointer(start: channel, count: count))
        self.buffer = buffer
        engine.attach(node)
        engine.connect(node, to: engine.mainMixerNode, format: format)
        guard (try? engine.start()) != nil else { return nil }
    }

    /// Returns when it ends or is stopped.
    func play() async {
        await withCheckedContinuation { ending in
            self.ending = ending
            node.scheduleBuffer(buffer, at: nil, completionCallbackType: .dataPlayedBack) { [weak self] _ in
                Task { @MainActor in self?.end() }
            }
            node.play()
        }
    }

    func stop() { end() }

    private func end() {
        guard let ending else { return }
        self.ending = nil
        node.stop()
        engine.stop()
        ending.resume()
    }
}
