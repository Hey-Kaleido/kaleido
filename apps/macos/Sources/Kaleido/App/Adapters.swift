import Foundation
import KaleidoInfrastructure
import KaleidoPorts

/// The outside world the app is wired to.
struct Adapters {
    /// Where preferences and the weekly journal are kept.
    let storage: UserDefaults
    /// Calendar and reminders.
    let agenda: any AgendaStore
    /// Whatever plays on this Mac.
    let player: any MusicPlayer
    /// The microphone.
    let voice: any VoiceInput
    /// The voice that answers.
    let speech: any VoiceOutput
    /// What the user copies.
    let clipboard: any ClipboardSource
    /// Keys and permissions.
    let secrets: any SecretStore

    /// The real ones, or invented ones inside the sandbox.
    static var current: Adapters {
        #if DEBUG
            if Sandbox.isOn { return Sandbox.adapters }
        #endif
        return Adapters(
            storage: .standard, agenda: EventKitAgenda(), player: SystemMusicPlayer(), voice: LocalVoiceInput(), speech: SystemVoiceOutput(),
            clipboard: PasteboardWatcher(), secrets: KeychainStore())
    }
}
