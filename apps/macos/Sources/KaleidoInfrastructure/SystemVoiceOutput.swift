@preconcurrency import AVFoundation
import KaleidoPorts
import NaturalLanguage

/// Speaks with the voices installed in macOS. The text never leaves the Mac.
@MainActor
public final class SystemVoiceOutput: NSObject, VoiceOutput {
    private let synthesizer = AVSpeechSynthesizer()
    private var ending: CheckedContinuation<Void, Never>?
    private var current: ObjectIdentifier?

    /// Creates the adapter; nothing sounds until asked.
    public override init() {
        super.init()
        synthesizer.delegate = self
    }

    /// Whether the speakers are off.
    public var isMuted: Bool { SoundDevices.isOutputMuted }

    /// Voices for the user's languages, best first. Novelty voices are left out.
    public var voices: [VoiceChoice] {
        let wanted = Locale.preferredLanguages.map(Self.language)
        return AVSpeechSynthesisVoice.speechVoices()
            .filter { wanted.contains(Self.language($0.language)) && !$0.voiceTraits.contains(.isNoveltyVoice) }
            .sorted { ($0.quality.rawValue, $1.name) > ($1.quality.rawValue, $0.name) }
            .map { VoiceChoice(id: $0.identifier, name: $0.name, language: $0.language) }
    }

    /// Two letters, or nil when it cannot be told.
    public func language(of text: String) -> String? { NLLanguageRecognizer.dominantLanguage(for: text).map { Self.language($0.rawValue) } }

    /// Says a text and returns when it ends or is stopped.
    public func speak(_ text: String, language: String?, voice: String, speed: Double) async {
        stop()
        let utterance = AVSpeechUtterance(string: text)
        utterance.voice = Self.voice(voice, for: language ?? self.language(of: text))
        utterance.rate = min(
            max(AVSpeechUtteranceDefaultSpeechRate * Float(speed), AVSpeechUtteranceMinimumSpeechRate), AVSpeechUtteranceMaximumSpeechRate)
        await withCheckedContinuation { ending in
            self.ending = ending
            current = ObjectIdentifier(utterance)
            synthesizer.speak(utterance)
        }
    }

    /// Stops at once.
    public func stop() {
        synthesizer.stopSpeaking(at: .immediate)
        end()
    }

    private func end() {
        ending?.resume()
        (ending, current) = (nil, nil)
    }

    /// The chosen voice, unless the answer came in another language.
    private static func voice(_ id: String, for spoken: String?) -> AVSpeechSynthesisVoice? {
        let chosen = AVSpeechSynthesisVoice(identifier: id)
        if let chosen, spoken == nil || language(chosen.language) == spoken { return chosen }
        guard let spoken else { return nil }
        let same = AVSpeechSynthesisVoice.speechVoices().filter { language($0.language) == spoken && !$0.voiceTraits.contains(.isNoveltyVoice) }
        let regions = Locale.preferredLanguages
        return same.max { one, other in
            (one.quality.rawValue, regions.contains(one.language) ? 1 : 0) < (other.quality.rawValue, regions.contains(other.language) ? 1 : 0)
        }
    }

    private nonisolated static func language(_ code: String) -> String { Locale(identifier: code).language.languageCode?.identifier ?? code }
}

extension SystemVoiceOutput: AVSpeechSynthesizerDelegate {
    /// The text was said in full.
    public nonisolated func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didFinish utterance: AVSpeechUtterance) { ended(utterance) }

    /// The text was cut short.
    public nonisolated func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didCancel utterance: AVSpeechUtterance) { ended(utterance) }

    private nonisolated func ended(_ utterance: AVSpeechUtterance) {
        let id = ObjectIdentifier(utterance)
        // The notice about an older text may arrive after the next one began.
        Task { @MainActor in if id == current { end() } }
    }
}
