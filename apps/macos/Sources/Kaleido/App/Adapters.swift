import Foundation
import KaleidoCore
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
    /// Picture of what plays.
    let artwork: any ArtworkSource
    /// Playlists and songs by name.
    let library: any MusicLibrary
    /// The microphone.
    let voice: any VoiceInput
    /// The voice that answers.
    let speech: any VoiceOutput
    /// The natural voice the user may download.
    let voiceLibrary: any VoiceLibrary
    /// Switches of this Mac.
    let controls: any SystemControls
    /// Requests for macOS.
    let tools: any SystemTools
    /// Tabs and pages.
    let browser: any WebBrowser
    /// Thinks requests over on this Mac.
    let reasoner: any Reasoner
    /// What the user copies.
    let clipboard: any ClipboardSource
    /// Films the screen.
    let recorder: any ScreenRecorder
    /// Finds the words of what plays.
    let lyrics: LyricsModel.Search
    /// Finds the town of the user.
    let towns: any TownFinder
    /// Asks for the weather.
    let weather: WeatherModel.Read
    /// Widgets of macOS.
    let widgets: any WidgetShelf
    /// Volume of each app.
    let mixer: any SoundMixer
    /// Reads the chat of a stream.
    let chat: ChatModel.Reader
    /// Downloads of other apps.
    let downloads: any DownloadSource
    /// New versions of the app.
    let updater: any AppUpdater
    /// Keys and permissions.
    let secrets: any SecretStore

    /// The real ones, or invented ones inside the sandbox.
    static var current: Adapters {
        #if DEBUG
            if Sandbox.isOn { return Sandbox.adapters }
        #endif
        let speech = NaturalVoiceOutput(system: SystemVoiceOutput())
        return Adapters(
            storage: .standard, agenda: EventKitAgenda(), player: SystemMusicPlayer(), artwork: ScriptedArtwork(), library: ScriptedMusicLibrary(),
            voice: LocalVoiceInput(),
            speech: speech,
            voiceLibrary: speech, controls: MacControls(), tools: MacTools(), browser: ScriptedBrowser(), reasoner: AppleReasoner(),
            clipboard: PasteboardWatcher(), recorder: SystemScreenRecorder(), lyrics: findLyrics(media:), towns: MapTownFinder(),
            weather: readWeather(town:stamp:), widgets: SystemWidgets(), mixer: SystemSoundMixer(),
            chat: { try await readTwitchChat(channel: $0, listener: $1) }, downloads: PublishedDownloads(),
            updater: BundleUpdater(), secrets: KeychainStore())
    }
}
