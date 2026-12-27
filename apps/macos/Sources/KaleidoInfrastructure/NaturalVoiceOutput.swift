@preconcurrency import AVFoundation
import KaleidoCore
import KaleidoPorts
import NaturalLanguage
import Synchronization

/// Speaks with the natural voice once the user downloads it, and with the voices of macOS otherwise.
@MainActor
public final class NaturalVoiceOutput: VoiceOutput, VoicePack {
    private static let prefix = "kaleido."
    private let system: any VoiceOutput
    private let natural: NaturalVoice
    private let languages = Set(naturalLanguages())
    private var player: SamplePlayer?
    private var turn = 0

    /// `system` covers the languages the natural voice does not know. The files live in `folder`.
    public init(system: any VoiceOutput, folder: URL = .applicationSupportDirectory.appending(path: "Kaleido/Voice")) {
        self.system = system
        natural = NaturalVoice(folder: folder.path)
    }

    /// Whether the speakers are off.
    public var isMuted: Bool { system.isMuted }

    /// Natural voices first, when installed.
    public var voices: [VoiceChoice] {
        (isInstalled ? naturalVoices().map { VoiceChoice(id: Self.prefix + $0, name: $0, language: "") } : []) + system.voices
    }

    /// Whether the natural voice can speak.
    public var isInstalled: Bool { natural.isReady() }

    /// Size of its download in bytes.
    public var size: Int64 { Int64(naturalVoiceSize()) }

    /// Says a text and returns when it ends or is stopped.
    public func speak(_ text: String, voice: String, speed: Double) async {
        stop()
        turn += 1
        let current = turn, isNatural = voice.hasPrefix(Self.prefix)
        if isNatural || voice.isEmpty, isInstalled, let language = language(of: text) {
            let name = isNatural ? String(voice.dropFirst(Self.prefix.count)) : naturalVoices()[0]
            if let samples = try? await natural.say(text: text, language: language, voice: name, speed: Float(speed)) {
                guard current == turn else { return }
                if let player = SamplePlayer(samples, rate: Double(naturalSampleRate())) {
                    self.player = player
                    await player.play()
                    return
                }
            }
            guard current == turn else { return }
        }
        await system.speak(text, voice: isNatural ? "" : voice, speed: speed)
    }

    /// Stops at once.
    public func stop() {
        turn += 1
        player?.stop()
        player = nil
        system.stop()
    }

    /// Downloads the natural voice.
    public func install(progress: @escaping @MainActor (Double) -> Void) async throws {
        let relay = ProgressRelay(progress)
        do {
            try await withTaskCancellationHandler {
                try await natural.download(listener: relay)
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

    /// Erases the natural voice.
    public func remove() throws {
        stop()
        do { try natural.remove() } catch { throw VoicePackError.noRoom }
    }

    /// Two letters, or nil when the natural voice does not speak it.
    private func language(of text: String) -> String? {
        let recognizer = NLLanguageRecognizer()
        recognizer.processString(text)
        guard let code = recognizer.dominantLanguage?.rawValue.prefix(2).lowercased(), languages.contains(code) else { return nil }
        return code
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
