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
    @ObservationIgnored private let pack: any VoicePack
    @ObservationIgnored private var download: Task<Void, Never>?
    /// Whether the natural voice is on this Mac.
    private(set) var hasNaturalVoice: Bool
    /// Part of the natural voice already downloaded, from 0 to 1; nil when nothing is being downloaded.
    private(set) var progress: Double?
    /// Why the natural voice was not installed or erased.
    private(set) var problem: String?
    /// True while something is being said.
    private(set) var isSpeaking = false
    @ObservationIgnored private var turn = 0

    /// Connects the voice and the music it interrupts.
    init(core: KaleidoCore, presence: PresenceModel, music: MusicModel, output: any VoiceOutput, pack: any VoicePack) {
        self.core = core
        self.presence = presence
        self.music = music
        self.output = output
        self.pack = pack
        hasNaturalVoice = pack.isInstalled
    }

    /// How answers sound.
    var settings: SpeechSettings {
        get { presence.settings.speech }
        set { presence.settings.speech = newValue }
    }

    /// Voices for the user's languages.
    var voices: [VoiceChoice] {
        // Reading it here refreshes the list when the natural voice arrives or leaves.
        _ = hasNaturalVoice
        return output.voices
    }

    /// Size of the natural voice in bytes.
    var packSize: Int64 { pack.size }

    /// Downloads the natural voice.
    func install() {
        guard download == nil else { return }
        (progress, problem) = (0, nil)
        download = Task { [weak self] in
            guard let self else { return }
            do { try await pack.install { [weak self] in if self?.progress != nil { self?.progress = $0 } } } catch {
                problem = Self.explain(error)
            }
            (progress, download, hasNaturalVoice) = (nil, nil, pack.isInstalled)
        }
    }

    /// Stops the download.
    func cancelInstall() { download?.cancel() }

    /// Erases the natural voice.
    func uninstall() {
        do { try pack.remove() } catch { problem = Self.explain(error) }
        hasNaturalVoice = pack.isInstalled
    }

    /// Says the short version of an answer to a spoken question, pausing the music meanwhile.
    func answer(_ text: String, askedByVoice: Bool) async {
        guard let words = core.spoken(text: text, askedByVoice: askedByVoice, isMuted: output.isMuted) else { return }
        await say(words)
    }

    /// Says a sample with the current voice.
    func tryOut() async { await say(String(localized: "This is how I sound.")) }

    /// Stops talking. Returns false when nothing was being said.
    @discardableResult
    func stop() -> Bool {
        guard isSpeaking else { return false }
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

    private func say(_ words: String) async {
        turn += 1
        let current = turn
        let pausesMusic = !isSpeaking && music.isPlaying
        isSpeaking = true
        if pausesMusic { await music.send(.pause) }
        // The user may have stopped it while the player answered.
        if current == turn { await output.speak(words, voice: settings.voice, speed: Double(settings.speed) / 100) }
        if pausesMusic { await music.send(.play) }
        if current == turn { isSpeaking = false }
    }
}
