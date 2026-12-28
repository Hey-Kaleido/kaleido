#if DEBUG
    import AppKit
    import KaleidoBoard
    import KaleidoCore
    import KaleidoInfrastructure
    import KaleidoPorts
    import SwiftUI
    import Synchronization

    /// Runs the whole app on invented data, so a capture never shows the user's own.
    enum Sandbox {
        /// True for `--stage`, `--snapshots` and `--rehearse-update`.
        static let isOn = !Set(ProcessInfo.processInfo.arguments).isDisjoint(with: ["--stage", "--snapshots", "--rehearse-update"])
        /// Follows the language the app was opened in.
        nonisolated static let isSpanish = Locale.preferredLanguages.first?.hasPrefix("es") == true
        /// The player scenarios turn on and off.
        static let player = SamplePlayer()
        /// The downloads a capture turns on and off.
        static let downloads = SampleDownloads()

        /// Chooses the text of the current language.
        nonisolated static func say(_ english: String, _ spanish: String) -> String { isSpanish ? spanish : english }

        /// Invented calendar, music and voice, with storage that starts clean.
        static var adapters: Adapters {
            let speech = SampleSpeech()
            return Adapters(
                storage: storage(), agenda: SampleAgenda(), player: player, artwork: SampleArtwork(), library: SampleLibrary(), voice: SampleVoice(),
                speech: speech,
                voiceLibrary: speech, controls: SampleControls(), tools: MacTools(), browser: SampleBrowser(), reasoner: AppleReasoner(),
                clipboard: SampleClipboard(), recorder: SampleRecorder(), lyrics: { _ in sampleLyrics }, towns: SampleTowns(),
                weather: { _, _ in sampleWeather },
                widgets: SampleWidgets(), mixer: SampleMixer(), chat: { SampleChat(listener: $1) }, downloads: downloads, updater: SampleUpdater(),
                secrets: SampleSecrets())
        }

        /// Invented words that fit the invented song.
        nonisolated private static var sampleLyrics: Lyrics {
            let lines = [
                (52.0, say("Morning leans against the window", "La mañana se apoya en la ventana")),
                (60, say("Every leaf is made of light", "Cada hoja está hecha de luz")),
                (68, say("Walk with me through the glass garden", "Camina conmigo por el jardín de vidrio")),
                (90, say("Nothing here will break tonight", "Nada aquí se rompe esta noche")),
                (100, say("Only colors, only rain", "Solo colores, solo lluvia")),
            ]
            return Lyrics(lines: lines.map { LyricLine(at: $0.0, text: $0.1) }, isTimed: true)
        }

        /// An invented afternoon that ends in rain.
        nonisolated private static var sampleWeather: WeatherNews {
            let skies: [Sky] = [.partlyCloudy, .clear, .partlyCloudy, .cloudy, .lightRain, .rain, .cloudy]
            let start = Date(timeIntervalSince1970: (Date.now.timeIntervalSince1970 / 3600).rounded(.down) * 3600)
            return .sample(
                steps: (0..<48).map { hour in
                    WeatherStep(
                        at: start.addingTimeInterval(Double(hour) * 3600).timestamp, sky: skies[hour % skies.count],
                        isNight: (11...21).contains(hour),
                        celsius: 21 + 6 * sin(Double(hour) / 24 * 2 * .pi))
                })
        }

        private static func storage() -> UserDefaults {
            let suite = "com.heykaleido.snapshots"
            guard let samples = UserDefaults(suiteName: suite) else { return .standard }
            samples.removePersistentDomain(forName: suite)
            samples.set(
                #"{"name":"\#(say("Sofia", "Sofía"))","sounds":false,"daily_brief":false,"awake_shortcut":false,"microphone_shortcut":false,"keeps_clips":true,"shows_lyrics":true,"chat_channel":"marea_norte","town":{"name":"\#(say("Porto Claro", "Puerto Claro"))","latitude":0,"longitude":0}}"#,
                forKey: "settings.v1")
            samples.set(journal, forKey: "journal.v1")
            return samples
        }

        /// A believable week up to today.
        private static var journal: String {
            let calendar = Calendar(identifier: .iso8601)
            let monday = calendar.dateInterval(of: .weekOfYear, for: .now)?.start ?? .now
            let days = [
                ["todo", "focus", "agent"], ["meeting", "todo", "agent", "focus"], ["focus", "todo"], ["agent", "meeting", "todo", "agent"],
                ["todo", "focus", "meeting"], ["todo"], [],
            ]
            let pieces = days.enumerated().flatMap { index, kinds in
                kinds.map { kind in (kind, monday.addingTimeInterval(Double(index) * 86_400 + 60)) }
            }
            let entries = pieces.filter { $0.1 <= .now }.map { #"{"kind":"\#($0.0)","at":"\#($0.1.formatted(.iso8601))"}"# }
            return #"{"pieces":[\#(entries.joined(separator: ","))]}"#
        }
    }

    /// A day with two events and three reminders.
    final class SampleAgenda: AgendaStore {
        private let state: Mutex<(meetings: [Meeting], todos: [Todo])>

        /// Places the events ahead of the current time.
        init() {
            let day = Calendar.current.startOfDay(for: .now)
            let first = max(day.addingTimeInterval(9.5 * 3600), Date.now.addingTimeInterval(12 * 60))
            let second = first.addingTimeInterval(5.5 * 3600)
            func meeting(_ title: String, _ start: Date, _ minutes: Double, link: String?) -> Meeting {
                Meeting(
                    id: title, title: title, start: start.timestamp, end: start.addingTimeInterval(minutes * 60).timestamp, isAllDay: false,
                    joinUrl: link)
            }
            let meetings = [
                meeting(Sandbox.say("Team standup", "Reunión de equipo"), first, 15, link: "https://meet.example.com/team"),
                meeting(Sandbox.say("Design review", "Revisión de diseño"), second, 60, link: nil),
            ]
            let todos = [Sandbox.say("Pay the electric bill", "Pagar la luz"), Sandbox.say("Send the proposal", "Enviar la propuesta")]
            state = Mutex((meetings, todos.map { Todo(id: $0, title: $0, due: nil, hasTime: false) }))
        }

        func access(_ kind: AgendaKind) async -> AccessState { .granted }
        func requestAccess(_ kind: AgendaKind) async -> Bool { true }
        func meetings(from start: Date, to end: Date) async -> [Meeting] {
            state.withLock { $0.meetings.filter { $0.start.date >= start && $0.start.date < end } }
        }
        func openTodos(dueBefore end: Date) async -> [Todo] { state.withLock { $0.todos } }
        func createMeeting(title: String, start: Date, end: Date, repeats: Repeat?) async throws {
            let new = Meeting(id: title, title: title, start: start.timestamp, end: end.timestamp, isAllDay: false, joinUrl: nil)
            state.withLock { $0.meetings.append(new) }
        }
        func createTodo(title: String, due: Date?, hasTime: Bool, repeats: Repeat?) async throws {
            state.withLock { $0.todos.append(Todo(id: title, title: title, due: due?.timestamp, hasTime: hasTime)) }
        }
        func setTodo(id: String, done: Bool) async throws { state.withLock { if done { $0.todos.removeAll { $0.id == id } } } }
        func changes() -> AsyncStream<Void> { AsyncStream { $0.finish() } }
    }

    /// Plays an invented song with a cover drawn from the brand's leaves.
    final class SamplePlayer: MusicPlayer {
        var onChange: ((MediaReading?) -> Void)?
        private var reading: MediaReading?

        /// Starts or removes the song.
        func set(playing: Bool) {
            reading =
                playing
                ? MediaReading(
                    appId: "com.apple.Music", title: Sandbox.say("Glass Garden", "Jardín de vidrio"), artist: "Marea Norte", isPlaying: true,
                    duration: 204, position: 71, measuredAt: Date.now.timeIntervalSince1970) : nil
            onChange?(reading)
        }

        func send(_ command: PlayerCommand, to service: MusicService?) async throws {}
    }

    /// Always allowed, with one cover.
    struct SampleArtwork: ArtworkSource {
        func access(to app: String) async -> ArtworkAccess { .granted }
        func requestAccess(to app: String) async -> Bool { true }
        @MainActor func artwork(for media: MediaReading) async -> Data? {
            let renderer = ImageRenderer(content: SampleCover())
            renderer.scale = 4
            return renderer.nsImage?.tiffRepresentation
        }
    }

    /// Knows one invented town.
    struct SampleTowns: TownFinder {
        func towns(named name: String) async throws -> [Town] { [Town(name: name, latitude: 0, longitude: 0)] }
    }

    /// Touches no real tab.
    struct SampleBrowser: WebBrowser {
        func run(_ action: BrowserAction, in browser: Browser?) async throws -> ToolOutcome { .done }
    }

    /// Four invented playlists and one song.
    struct SampleLibrary: MusicLibrary {
        func services() async -> [MusicService] { [.spotify, .appleMusic] }
        func access() async -> ArtworkAccess { .granted }
        func requestAccess() async -> Bool { true }
        func playlists() async -> [MusicItem] {
            [("Focus", "Concentración"), ("Sunday kitchen", "Cocina de domingo"), ("Night drive", "Manejar de noche"), ("Gym", "Gym")].map {
                MusicItem(id: $0.0, title: Sandbox.say($0.0, $0.1), artist: "", isPlaylist: true)
            }
        }
        func songs(matching text: String) async -> [MusicItem] {
            [MusicItem(id: "1", title: Sandbox.say("Glass Garden", "Jardín de vidrio"), artist: "Marea Norte", isPlaylist: false)]
        }
        @MainActor func cover(of item: MusicItem) async -> Data? {
            // One never arrives, so the loading look can be seen.
            if item.id == "Gym" { try? await Task.sleep(for: .seconds(600)) }
            let renderer = ImageRenderer(content: SampleCover().hueRotation(.degrees(Double(item.title.count * 37 % 360))))
            renderer.scale = 3
            return renderer.nsImage?.tiffRepresentation
        }
        func play(_ item: MusicItem) async throws {}
        func play(uri: String) async throws {}
        func search(_ text: String, in service: MusicService) async throws {}
    }

    /// The same cover the website and the videos use.
    private struct SampleCover: View {
        var body: some View {
            Canvas { context, _ in
                func fill(_ color: Color, _ build: (inout Path) -> Void) {
                    var path = Path()
                    build(&path)
                    context.fill(path, with: .color(color))
                }
                fill(Palette.blush) { $0.addRect(CGRect(x: 0, y: 0, width: 80, height: 80)) }
                fill(Palette.ember) {
                    $0.move(to: CGPoint(x: 0, y: 80))
                    $0.addLine(to: CGPoint(x: 0, y: 40))
                    $0.addArc(center: CGPoint(x: 40, y: 40), radius: 40, startAngle: .degrees(180), endAngle: .degrees(270), clockwise: false)
                    $0.addLine(to: CGPoint(x: 40, y: 40))
                    $0.addArc(center: CGPoint(x: 0, y: 40), radius: 40, startAngle: .degrees(0), endAngle: .degrees(90), clockwise: false)
                }
                fill(Color(red: 0.04, green: 0.04, blue: 0.05)) {
                    $0.move(to: CGPoint(x: 80, y: 0))
                    $0.addLine(to: CGPoint(x: 80, y: 40))
                    $0.addArc(center: CGPoint(x: 40, y: 40), radius: 40, startAngle: .degrees(0), endAngle: .degrees(90), clockwise: false)
                    $0.addLine(to: CGPoint(x: 40, y: 40))
                    $0.addArc(center: CGPoint(x: 80, y: 40), radius: 40, startAngle: .degrees(180), endAngle: .degrees(270), clockwise: false)
                }
                fill(Palette.sun) { $0.addEllipse(in: CGRect(x: 51, y: 11, width: 18, height: 18)) }
            }
            .frame(width: 80, height: 80)
        }
    }

    /// Pretends to hear a request.
    final class SampleVoice: VoiceInput {
        private var output: AsyncThrowingStream<VoiceEvent, any Error>.Continuation?
        private var speech: Task<Void, Never>?

        func start() async throws -> AsyncThrowingStream<VoiceEvent, any Error> {
            let (events, output) = AsyncThrowingStream.makeStream(of: VoiceEvent.self)
            self.output = output
            speech = Task {
                let words = Sandbox.say("Schedule a meeting with Ana on Monday at 4", "Agenda junta con Ana el lunes a las 4").split(separator: " ")
                for step in 0..<400 where !Task.isCancelled {
                    let swell = 0.5 + 0.28 * sin(Double(step) * 0.55) + 0.2 * sin(Double(step) * 1.7)
                    output.yield(.level(Float(step / 3 - 5 > words.count ? 0.08 : swell)))
                    if step > 14, (step - 14) % 4 == 0 { output.yield(.text(words.prefix((step - 14) / 4).joined(separator: " "))) }
                    try? await Task.sleep(for: .milliseconds(50))
                }
            }
            return events
        }

        func finish() {
            speech?.cancel()
            output?.finish()
        }

        func stop() { finish() }
    }

    /// Pretends to talk, in silence.
    final class SampleSpeech: VoiceOutput, VoiceLibrary {
        private(set) var packs = [
            VoicePack(
                id: "sample", name: "Supertonic 2", author: "Supertone", license: URL(string: "https://heykaleido.com"),
                languages: ["en", "es", "fr", "ko", "pt"], size: 268_000_000, isInstalled: false)
        ]
        let voices = [VoiceChoice(id: "sample", name: "Paulina", language: "es-MX")]
        let isMuted = false
        private var wait: Task<Void, Never>?

        func language(of text: String) -> String? { nil }
        func speak(_ text: String, language: String?, voice: String, speed: Double) async {
            wait = Task { try? await Task.sleep(for: .seconds(6)) }
            await wait?.value
        }
        func stop() { wait?.cancel() }
        func install(_ id: VoicePack.ID, progress: @escaping @MainActor (Double) -> Void) async throws { packs[0].isInstalled = true }
        func remove(_ id: VoicePack.ID) throws { packs[0].isInstalled = false }
    }

    /// Two invented files.
    final class SampleDownloads: DownloadSource {
        var isOn = false
        /// Whether something is on its way.
        var isBusy = false
        private let ids = [UUID(), UUID()]
        func read() -> [FileDownload] {
            guard isBusy else { return [] }
            return [
                FileDownload(
                    id: ids[0], name: Sandbox.say("Brand guide.pdf", "Guía de marca.pdf"), fraction: 0.62, secondsLeft: 48, isCancellable: true),
                FileDownload(id: ids[1], name: "", fraction: 0.18, secondsLeft: 190, isCancellable: true),
            ]
        }
        func cancel(_ id: FileDownload.ID) { isBusy = false }
    }

    /// Offers a version that is never installed.
    final class SampleUpdater: AppUpdater {
        let version = "1.0.0"
        func check() async throws -> AppUpdate? { AppUpdate(version: "1.1.0", notes: URL(string: "https://heykaleido.com"), size: 18_000_000) }
        func install(progress: @escaping @MainActor (Double) -> Void) async throws { progress(1) }
        func relaunch() {}
    }

    /// Switches that move nothing.
    final class SampleControls: SystemControls {
        private var state = ControlState(volume: 0.6, isMicrophoneMuted: false, isWiFiOn: true, isDark: true)
        func read() -> ControlState { state }
        func set(volume: Double) { state.volume = volume }
    }

    /// Invented texts, one per second.
    final class SampleClipboard: ClipboardSource {
        private var texts = [
            "https://example.com/brief", Sandbox.say("Meet at the main entrance at 7:30", "Nos vemos en la entrada principal a las 7:30"), "#FF5B2E",
        ]

        func next() -> CopiedText? { texts.popLast().map { CopiedText(text: $0, isSecret: false) } }
        func skip() {}
        func copy(_ text: String) {}
    }

    /// Never films anything.
    final class SampleRecorder: ScreenRecorder {
        var onEnd: ((Result<URL, any Error>) -> Void)?
        func start() async throws -> Bool { true }
        func stop() async { onEnd?(.success(URL(filePath: "/etc/hosts"))) }
    }

    /// Widgets that nobody placed, so the sandbox writes nothing.
    struct SampleWidgets: WidgetShelf {
        func publish(_ board: WidgetBoard, drawing names: Set<WidgetName>) {}
        func clear() {}
        func placed() async -> Set<WidgetName>? { [] }
        func requests() -> AsyncStream<WidgetRequest> { AsyncStream { _ in } }
    }

    /// Three apps that make no sound.
    final class SampleMixer: SoundMixer {
        let apps = [(Sandbox.say("Music", "Música"), "com.apple.Music"), ("Podcasts", "com.apple.podcasts"), ("Safari", "com.apple.Safari")].map {
            name, id in
            SoundingApp(id: id, name: name, url: NSWorkspace.shared.urlForApplication(withBundleIdentifier: id))
        }
        let outputs = [
            SoundOutput(id: "1", name: Sandbox.say("MacBook Pro Speakers", "Bocinas (MacBook Pro)")),
            SoundOutput(id: "2", name: Sandbox.say("Headphones", "Audífonos")),
        ]
        private(set) var output: String? = "1"
        func use(output: String) { self.output = output }
        func set(volume: Double, for app: String) async {}
        func refresh() {}
    }

    /// An invented chat.
    final class SampleChat {
        init(listener: any ChatListener) {
            let lines = [
                ("Vera", 0xFFA9D6, Sandbox.say("that cover came out great", "esa portada quedó increíble")),
                ("kiwi_dev", 0x35D07F, Sandbox.say("what font is that?", "¿qué fuente es esa?")),
                ("Tomás", 0x4CB4FF, Sandbox.say("first time catching it live!", "¡primera vez que llego en vivo!")),
                ("lofi_lu", 0xFFC21A, "GG"),
            ]
            listener.chatChanged(
                messages: lines.map { ChatMessage(id: $0.0, login: $0.0, author: $0.0, color: UInt32($0.1), text: $0.2) })
        }
    }

    /// Never touches the user's Keychain.
    struct SampleSecrets: SecretStore {
        func contains(_ name: String) -> Bool { false }
        func read(_ name: String) -> String? { nil }
        func save(_ secret: String, for name: String) {}
        func delete(_ name: String) {}
    }
#endif
