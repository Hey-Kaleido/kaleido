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
    /// True while something is being said.
    private(set) var isSpeaking = false
    @ObservationIgnored private var turn = 0

    /// Connects the voice and the music it interrupts.
    init(core: KaleidoCore, presence: PresenceModel, music: MusicModel, output: any VoiceOutput) {
        self.core = core
        self.presence = presence
        self.music = music
        self.output = output
    }

    /// How answers sound.
    var settings: SpeechSettings {
        get { presence.settings.speech }
        set { presence.settings.speech = newValue }
    }

    /// Voices for the user's languages.
    var voices: [VoiceChoice] { output.voices }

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
