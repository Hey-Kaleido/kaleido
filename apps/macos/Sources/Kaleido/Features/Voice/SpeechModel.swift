import Foundation
import KaleidoCore
import KaleidoPorts
import Observation

/// Says answers out loud when the shared rules allow it.
@Observable
final class SpeechModel {
    @ObservationIgnored private let core: KaleidoCore
    @ObservationIgnored private let presence: PresenceModel
    @ObservationIgnored private let music: MusicModel
    @ObservationIgnored private let output: any VoiceOutput
    @ObservationIgnored private let library: any VoiceLibrary
    @ObservationIgnored private var download: Task<Void, Never>?
    /// Natural voices, installed or not.
    private(set) var packs: [VoicePack]
    /// The one being downloaded and how much of it, from 0 to 1.
    private(set) var progress: (id: VoicePack.ID, fraction: Double)?
    /// Why a natural voice was not installed or erased.
    private(set) var problem: String?
    /// True while something is being said.
    private(set) var isSpeaking = false
    @ObservationIgnored private var turn = 0

    /// Connects the voice and the music it interrupts.
    init(core: KaleidoCore, presence: PresenceModel, music: MusicModel, output: any VoiceOutput, library: any VoiceLibrary) {
        self.core = core
        self.presence = presence
        self.music = music
        self.output = output
        self.library = library
        packs = library.packs
    }

    /// How answers sound.
    var settings: SpeechSettings {
        get { presence.settings.speech }
        set { presence.settings.speech = newValue }
    }

    /// Voices for the user's languages.
    var voices: [VoiceChoice] {
        // Reading them here refreshes the list when a natural voice arrives or leaves.
        _ = packs
        return output.voices
    }

    /// Downloads a natural voice, one at a time.
    func install(_ id: VoicePack.ID) {
        guard download == nil else { return }
        (progress, problem) = ((id, 0), nil)
        download = Task { [weak self] in
            guard let self else { return }
            do { try await library.install(id) { [weak self] in if self?.progress != nil { self?.progress = (id, $0) } } } catch {
                problem = Self.explain(error)
            }
            (progress, download, packs) = (nil, nil, library.packs)
        }
    }

    /// Stops the download.
    func cancelInstall() { download?.cancel() }

    /// Erases a natural voice.
    func uninstall(_ id: VoicePack.ID) {
        do { try library.remove(id) } catch { problem = Self.explain(error) }
        packs = library.packs
    }

    /// Says the short version of an answer to a spoken question, or all of it when the user asked to hear it whole.
    func answer(_ text: String, askedByVoice: Bool, isWhole: Bool = false) async {
        let language = output.language(of: text)
        await say(core.spoken(text: text, askedByVoice: askedByVoice, askedAloud: isWhole, isMuted: output.isMuted), language: language) { _ in }
    }

    /// Counts out loud in the language of the request. Returns false when the rules ask for silence.
    func count(from first: UInt32, to last: UInt32, asked request: String, each: @escaping (UInt32) -> Void) -> Bool {
        guard !core.spoken(text: "1", askedByVoice: true, askedAloud: true, isMuted: output.isMuted).isEmpty else { return false }
        let language = output.language(of: request), words = NumberFormatter()
        words.numberStyle = .spellOut
        if let language { words.locale = Locale(identifier: language) }
        let numbers = stride(from: Int64(first), through: Int64(last), by: first <= last ? 1 : -1)
        let texts = numbers.lazy.map { words.string(from: $0 as NSNumber) ?? "\($0)" }
        Task { await say(texts, language: language) { each(first <= last ? first + UInt32($0) : first - UInt32($0)) } }
        return true
    }

    /// Says a sample with the current voice.
    func tryOut() async { await say([String(localized: "This is how I sound.")]) { _ in } }

    /// Stops talking. Returns false when nothing was being said.
    @discardableResult
    func stop() -> Bool {
        guard isSpeaking else { return false }
        turn += 1
        isSpeaking = false
        output.stop()
        return true
    }

    private static func explain(_ error: any Error) -> String? {
        switch error as? VoicePackError {
        case .cancelled: nil
        case .unreachable: String(localized: "The voice could not be downloaded. Check your connection and try again.")
        case .damaged: String(localized: "The download arrived damaged. Try again.")
        case .noRoom, nil: String(localized: "The voice could not be saved or erased. Check the free space.")
        }
    }

    /// Says each text after the previous one, pausing the music meanwhile.
    private func say(_ texts: some Sequence<String>, language: String? = nil, each: (Int) -> Void) async {
        guard texts.contains(where: { _ in true }) else { return }
        turn += 1
        let current = turn
        let pausesMusic = !isSpeaking && music.isPlaying
        isSpeaking = true
        if pausesMusic { await music.send(.pause) }
        let (voice, speed) = (settings.voice, Double(settings.speed) / 100)
        var rest = texts.makeIterator(), next = rest.next(), index = 0
        while let text = next {
            next = rest.next()
            each(index)
            index += 1
            output.prepare(text, language: language, voice: voice, speed: speed)
            if let next { output.prepare(next, language: language, voice: voice, speed: speed) }
            await output.speak(text, language: language, voice: voice, speed: speed)
            // The user may have stopped it meanwhile.
            guard current == turn else { break }
        }
        if pausesMusic { await music.send(.play) }
        if current == turn { isSpeaking = false }
    }
}
