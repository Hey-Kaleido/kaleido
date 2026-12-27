@preconcurrency import AVFoundation
import KaleidoPorts
import Speech

/// Transcribes the user's languages, all at once, with Apple's on-device model. Audio never leaves the Mac.
@MainActor
public final class LocalVoiceInput: VoiceInput {
    private var engine: AVAudioEngine?
    private var input: AsyncStream<AnalyzerInput>.Continuation?
    private var session: Task<Void, Never>?
    private var analyzer: SpeechAnalyzer?
    private static let lastWords = Duration.seconds(1.5)
    private static let mostLanguages = 3
    private static let usualRegions = ["en": "en_US", "es": "es_MX", "fr": "fr_FR", "pt": "pt_BR"]

    /// Creates the adapter without touching the microphone.
    public init() {}

    /// Downloads missing languages ahead of time, once the user has allowed the microphone.
    public func prepare() async {
        guard AVCaptureDevice.authorizationStatus(for: .audio) == .authorized else { return }
        try? await Self.install(Self.transcribers())
    }

    /// Asks for the microphone, downloads the language if needed and starts listening.
    public func start() async throws -> AsyncThrowingStream<VoiceEvent, any Error> {
        stop()
        guard SpeechTranscriber.isAvailable else { throw VoiceError.unavailable }
        guard await AVCaptureDevice.requestAccess(for: .audio) else { throw VoiceError.notAllowed }
        let transcribers = try await Self.ready()
        let modules = transcribers.map(\.module)
        guard let format = await SpeechAnalyzer.bestAvailableAudioFormat(compatibleWith: modules) else { throw VoiceError.unsupported }

        let engine = AVAudioEngine()
        let natural = engine.inputNode.outputFormat(forBus: 0)
        guard natural.sampleRate > 0, let converter = AVAudioConverter(from: natural, to: format) else { throw VoiceError.unsupported }
        let analyzer = SpeechAnalyzer(modules: modules)
        let (audio, input) = AsyncStream.makeStream(of: AnalyzerInput.self)
        let (events, output) = AsyncThrowingStream.makeStream(of: VoiceEvent.self)
        engine.inputNode.installTap(onBus: 0, bufferSize: 2048, format: natural, block: Self.tap(converter, format, input, output))
        try await analyzer.start(inputSequence: audio)
        engine.prepare()
        try engine.start()
        self.engine = engine
        self.input = input
        self.analyzer = analyzer
        session = Task {
            do {
                try await Self.follow(transcribers, output)
                output.finish()
            } catch {
                output.finish(throwing: error)
            }
            await analyzer.cancelAndFinishNow()
        }
        return events
    }

    /// Turns the microphone off and waits briefly for the last words.
    public func finish() {
        guard engine != nil, let analyzer, let session else { return }
        silence()
        Task { try? await analyzer.finalizeAndFinishThroughEndOfInput() }
        Task {
            try? await Task.sleep(for: Self.lastWords)
            session.cancel()
        }
    }

    /// Turns the microphone off and closes the stream.
    public func stop() {
        silence()
        session?.cancel()
        (session, analyzer) = (nil, nil)
    }

    private typealias Transcriber = (language: String, module: SpeechTranscriber)

    /// One model for each language the user has on this Mac.
    private static func transcribers() async -> [Transcriber] {
        let supported = await SpeechTranscriber.supportedLocales
        var found: [Transcriber] = []
        for wanted in Locale.preferredLanguages.map(Locale.init(identifier:)) {
            guard let language = wanted.language.languageCode?.identifier, !found.contains(where: { $0.language == language }) else { continue }
            let same = supported.filter { $0.language.languageCode?.identifier == language }
            // Apple's own match for a region it lacks is arbitrary: English from Mexico becomes English from Singapore.
            let match =
                same.first { $0.region != nil && $0.region == wanted.region } ?? same.first { $0.identifier == usualRegions[language] } ?? same.first
            guard let match else { continue }
            let module = SpeechTranscriber(
                locale: match, transcriptionOptions: [], reportingOptions: [.volatileResults, .fastResults],
                attributeOptions: [.transcriptionConfidence])
            found.append((language, module))
        }
        return Array(found.prefix(mostLanguages))
    }

    private static func install(_ transcribers: [Transcriber]) async throws {
        guard let request = try await AssetInventory.assetInstallationRequest(supporting: transcribers.map(\.module)) else { return }
        try await request.downloadAndInstall()
    }

    /// Without a connection, the languages already on this Mac still work.
    private static func ready() async throws -> [Transcriber] {
        let wanted = await transcribers()
        guard !wanted.isEmpty else { throw VoiceError.unsupported }
        do {
            try await install(wanted)
            return wanted
        } catch {
            var installed: [Transcriber] = []
            for item in wanted where await AssetInventory.status(forModules: [item.module]) == .installed { installed.append(item) }
            if installed.isEmpty { throw error }
            return installed
        }
    }

    /// Reports the best version each time a model hears something new.
    private static func follow(
        _ transcribers: [Transcriber], _ output: AsyncThrowingStream<VoiceEvent, any Error>.Continuation
    ) async throws {
        var hearing = Hearing(languages: transcribers.map(\.language))
        let (heard, report) = AsyncThrowingStream.makeStream(of: (String, SpeechTranscriber.Result).self)
        let readers = Task {
            do {
                try await withThrowingTaskGroup(of: Void.self) { group in
                    for (language, module) in transcribers {
                        group.addTask { for try await result in module.results { report.yield((language, result)) } }
                    }
                    try await group.waitForAll()
                }
                report.finish()
            } catch { report.finish(throwing: error) }
        }
        defer { readers.cancel() }
        for try await (language, result) in heard {
            let scores = result.text.runs.compactMap(\.transcriptionConfidence)
            let confidence = scores.isEmpty ? nil : scores.reduce(0, +) / Double(scores.count)
            hearing.hear(String(result.text.characters), in: language, isFinal: result.isFinal, confidence: confidence)
            output.yield(.text(hearing.best))
        }
    }

    private func silence() {
        engine?.inputNode.removeTap(onBus: 0)
        engine?.stop()
        input?.finish()
        (engine, input) = (nil, nil)
    }

    /// Built outside the main actor because Core Audio calls it on its own thread.
    private nonisolated static func tap(
        _ converter: AVAudioConverter, _ format: AVAudioFormat, _ input: AsyncStream<AnalyzerInput>.Continuation,
        _ output: AsyncThrowingStream<VoiceEvent, any Error>.Continuation
    ) -> AVAudioNodeTapBlock {
        { buffer, _ in
            output.yield(.level(loudness(buffer)))
            let capacity = AVAudioFrameCount(Double(buffer.frameLength) * format.sampleRate / buffer.format.sampleRate) + 32
            guard let converted = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: capacity) else { return }
            nonisolated(unsafe) var pending: AVAudioPCMBuffer? = buffer
            let status = converter.convert(to: converted, error: nil) { _, state in
                defer { pending = nil }
                state.pointee = pending == nil ? .noDataNow : .haveData
                return pending
            }
            if status != .error, converted.frameLength > 0 { input.yield(AnalyzerInput(buffer: converted)) }
        }
    }

    private nonisolated static func loudness(_ buffer: AVAudioPCMBuffer) -> Float {
        guard let samples = buffer.floatChannelData?[0], buffer.frameLength > 0 else { return 0 }
        let sum = (0..<Int(buffer.frameLength)).reduce(Float(0)) { $0 + samples[$1] * samples[$1] }
        let decibels = 10 * log10(max(sum / Float(buffer.frameLength), 1e-10))
        return min(max((decibels + 55) / 45, 0), 1)
    }
}
