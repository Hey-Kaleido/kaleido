import Foundation
import MLX
import MLXAudioCore
import MLXAudioTTS

/// Keeps one model in memory and speaks with it.
@MainActor
final class Speaker {
    private static let cache = 256 * 1024 * 1024
    private static let names = [
        "de": "German", "en": "English", "es": "Spanish", "fr": "French", "it": "Italian", "ja": "Japanese", "ko": "Korean", "pt": "Portuguese",
        "ru": "Russian", "zh": "Chinese",
    ]

    private var folder = ""
    private var model: (any SpeechGenerationModel & Sendable)?

    init() { Memory.cacheLimit = Self.cache }

    /// Returns mono samples from -1 to 1.
    func say(_ request: Request) async throws -> [Float] {
        let place = URL(filePath: request.folder, directoryHint: .isDirectory)
        let model = try await model(for: request, in: place)
        MLXRandom.seed(Self.seed(of: request.voice))
        // Neither model always notices the end of a text, so its length sets a limit.
        let limit = 40 + request.text.count * 3
        switch request.engine {
        case .qwen3:
            return try await model.generate(
                text: request.text, voice: "\(request.voice), \(request.style)", refAudio: nil, refText: nil, language: Self.names[request.language],
                generationParameters: GenerateParameters(maxTokens: limit, temperature: 0.8, topP: 0.95, repetitionPenalty: 1.05)
            ).asArray(Float.self)
        case .voxcpm2:
            let reference = try await reference(for: request, in: place, model: model)
            return try await model.generate(
                text: request.text, voice: nil, refAudio: reference, refText: nil, language: nil,
                generationParameters: GenerateParameters(maxTokens: limit, temperature: 1)
            ).asArray(Float.self)
        }
    }

    private func model(for request: Request, in place: URL) async throws -> any SpeechGenerationModel & Sendable {
        if folder == request.folder, let model { return model }
        model = nil
        Memory.clearCache()
        let loaded: any SpeechGenerationModel & Sendable =
            switch request.engine {
            case .qwen3: try await Qwen3TTSModel.fromModelDirectory(place)
            case .voxcpm2: try await VoxCPM2Model.fromModelDirectory(place, hfToken: nil)
            }
        (folder, model) = (request.folder, loaded)
        return loaded
    }

    /// The model invents a speaker each time it reads a description, so the first one is kept and imitated.
    private func reference(for request: Request, in place: URL, model: any SpeechGenerationModel & Sendable) async throws -> MaterializedArray {
        let file = place.appending(path: "speakers/\(request.voice)-\(request.language).wav")
        if !FileManager.default.fileExists(atPath: file.path) {
            let samples = try await model.generate(
                text: "(\(request.style))\(request.sample)", voice: nil, refAudio: nil, refText: nil, language: nil,
                generationParameters: GenerateParameters(maxTokens: 40 + request.sample.count * 3, temperature: 1)
            ).asArray(Float.self)
            try FileManager.default.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
            let unfinished = file.deletingPathExtension().appendingPathExtension("part.wav")
            try AudioUtils.writeWavFile(samples: samples, sampleRate: model.sampleRate, fileURL: unfinished)
            try FileManager.default.moveItem(at: unfinished, to: file)
        }
        return try loadAudioArray(from: file, sampleRate: model.sampleRate).1
    }

    /// The same speaker draws the same numbers in every launch.
    private static func seed(of voice: String) -> UInt64 {
        voice.utf8.reduce(14_695_981_039_346_656_037) { ($0 ^ UInt64($1)) &* 1_099_511_628_211 }
    }
}
