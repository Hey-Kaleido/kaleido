import AppKit
import Foundation
import KaleidoCore
import KaleidoPorts
import SwiftUI
import Synchronization
import Testing

@testable import Kaleido

final class QuietHost: SystemHost {
    func holdAwake(keepDisplayAwake: Bool) {}
    func releaseAwake() {}
    func presenceAuthorized() -> Bool { false }
    func secondsSinceInput() -> Double { 0 }
    func nudge() {}
    func runningAppIds() -> [String] { [] }
    func loadSettings() -> String? { nil }
    func saveSettings(json: String) {}
    func loadJournal() -> String? { nil }
    func saveJournal(json: String) {}
}

private actor MemoryAgenda: AgendaStore {
    var granted = true
    private(set) var todos: [Todo] = []
    private(set) var habits: [String: Repeat] = [:]
    init(granted: Bool = true) { self.granted = granted }
    func access(_ kind: AgendaKind) -> AccessState { granted ? .granted : .notAsked }
    func requestAccess(_ kind: AgendaKind) -> Bool { granted }
    func meetings(from start: Date, to end: Date) -> [Meeting] { [] }
    func openTodos(dueBefore end: Date) -> [Todo] { todos }
    func createMeeting(title: String, start: Date, end: Date, repeats: Repeat?) {}
    func createTodo(title: String, due: Date?, hasTime: Bool, repeats: Repeat?) {
        habits[title] = repeats
        todos.append(Todo(id: title, title: title, due: due?.timestamp, hasTime: hasTime))
    }
    func setTodo(id: String, done: Bool) {}
    nonisolated func changes() -> AsyncStream<Void> { AsyncStream { $0.finish() } }
}

private final class SilentPlayer: MusicPlayer {
    var onChange: ((MediaReading?) -> Void)?
    private(set) var sent: [(PlayerCommand, MusicService?)] = []
    var failure: PlayerError? = .noPlayer
    func send(_ command: PlayerCommand, to service: MusicService?) async throws {
        if let failure { throw failure }
        sent.append((command, service))
    }
}

/// Answers each form with what the test wrote. Without answers it is a Mac without a model.
private actor FakeReasoner: Reasoner {
    nonisolated let isReady: Bool
    private var answers: [[[String]]?]
    init(_ answers: [[[String]]?] = []) {
        isReady = !answers.isEmpty
        self.answers = answers
    }
    nonisolated func prepare() {}
    func fill(form: Questionnaire) -> [[String]]? { answers.isEmpty ? nil : answers.removeFirst() }
    func write(prompt: Prompt) -> String { "Here: \(prompt.question)" }
}

/// A player the user has not been asked about yet.
private actor ShyArtwork: ArtworkSource {
    private var isAllowed = false
    private let picture: Data?
    init(picture: Data? = nil) { self.picture = picture }
    func access(to app: String) -> ArtworkAccess { isAllowed ? .granted : .notAsked }
    func requestAccess(to app: String) -> Bool {
        isAllowed = true
        return true
    }
    func artwork(for media: MediaReading) -> Data? { picture }
}

private actor FakeLibrary: MusicLibrary {
    private(set) var played: [String] = []
    private(set) var searched: [String] = []
    private var isAllowed: Bool
    init(isAllowed: Bool = true) { self.isAllowed = isAllowed }
    func services() -> [MusicService] { [.spotify, .appleMusic] }
    func access() -> ArtworkAccess { isAllowed ? .granted : .notAsked }
    func requestAccess() -> Bool {
        isAllowed = true
        return true
    }
    func playlists() -> [MusicItem] { [MusicItem(id: "p1", title: "Música para dormir", artist: "", isPlaylist: true)] }
    func songs(matching text: String) -> [MusicItem] {
        text == "Luna Azul" ? [MusicItem(id: "s1", title: "Luna Azul", artist: "Nobody", isPlaylist: false)] : []
    }
    func cover(of item: MusicItem) -> Data? { nil }
    func play(_ item: MusicItem) { played.append(item.id) }
    func play(uri: String) { played.append(uri) }
    func search(_ text: String, in service: MusicService) { searched.append(text) }
}

private actor FakeTools: SystemTools {
    private(set) var ran: [SystemTool] = []
    private func app(_ name: String) -> AppChoice { AppChoice(name: name, url: URL(filePath: "/Applications/\(name).app")) }
    func run(_ tool: SystemTool) throws -> ToolOutcome {
        ran.append(tool)
        if case .openApp("Chrome", _) = tool { return .choices([app("Google Chrome"), app("Chrome Beta")]) }
        if case .openApp(let name, _) = tool, name != "Chrome Beta" { throw ToolError.notFound(name) }
        return .done
    }
}

private actor FakeBrowser: WebBrowser {
    private(set) var ran: [BrowserAction] = []
    func run(_ action: BrowserAction, in browser: Browser?) throws -> ToolOutcome {
        if case .back = action { throw ToolError.refused(by: "Safari") }
        ran.append(action)
        return action == .copyAddress ? .copied("https://heykaleido.com") : .done
    }
}

private final class QuietVoice: VoiceOutput, VoiceLibrary {
    private(set) var packs = ["one", "two"].map {
        VoicePack(id: $0, name: $0, author: "", license: nil, languages: ["en"], size: 1, isInstalled: false)
    }
    var failure: VoicePackError?
    let voices: [VoiceChoice] = []
    var isMuted = false
    private(set) var said: [String] = []
    private var wait: CheckedContinuation<Void, Never>?
    func language(of text: String) -> String? { "es" }
    func speak(_ text: String, language: String?, voice: String, speed: Double) async {
        said.append(text)
        await withCheckedContinuation { wait = $0 }
    }
    func stop() {
        wait?.resume()
        wait = nil
    }
    func install(_ id: VoicePack.ID, progress: @escaping @MainActor (Double) -> Void) async throws {
        progress(0.5)
        if let failure { throw failure }
        mark(id, true)
    }
    func remove(_ id: VoicePack.ID) throws { mark(id, false) }
    private func mark(_ id: VoicePack.ID, _ isInstalled: Bool) {
        for index in packs.indices where packs[index].id == id { packs[index].isInstalled = isInstalled }
    }
}

private final class FakeClipboard: ClipboardSource {
    var texts: [CopiedText] = []
    func next() -> CopiedText? { texts.isEmpty ? nil : texts.removeFirst() }
    func skip() { texts = [] }
    func copy(_ text: String) {}
}

private final class ScriptedVoice: VoiceInput {
    let words: [String]
    var onStart: () -> Void = {}
    var onFinish: () -> Void = {}
    init(_ words: [String] = []) { self.words = words }
    func start() async throws -> AsyncThrowingStream<VoiceEvent, any Error> {
        onStart()
        return AsyncThrowingStream { output in
            for word in words { output.yield(.text(word)) }
            output.finish()
        }
    }
    func finish() { onFinish() }
    func stop() {}
}

private final class FakeRecorder: ScreenRecorder {
    var onEnd: ((Result<URL, any Error>) -> Void)?
    var accepts = true
    private(set) var isRecording = false
    func start() async throws -> Bool {
        isRecording = accepts
        return accepts
    }
    func stop() async {
        isRecording = false
        onEnd?(.success(URL(filePath: "/tmp/a.mp4")))
    }
}

private final class FakeMixer: SoundMixer {
    let apps = [SoundingApp(id: "a", name: "Spotify", url: nil), SoundingApp(id: "b", name: "Safari", url: nil)]
    let outputs: [SoundOutput] = []
    let output: String? = nil
    var isSilent = false
    private(set) var volumes: [String: Double] = [:]
    func use(output: String) {}
    func set(volume: Double, for app: String) async throws {
        if isSilent { throw MixerError.nothingHeard }
        volumes[app] = volume
    }
    func refresh() {}
}

private final class FakeControls: SystemControls {
    var state = ControlState(volume: 0.5, isMuted: true, isWiFiOn: true)
    private(set) var reads = 0
    func read() -> ControlState {
        reads += 1
        return state
    }
    func set(volume: Double) { state.volume = volume }
}

/// Knows some towns and one forecast, and counts the questions.
private final class FakeWeather: TownFinder, @unchecked Sendable {
    var known: [Town] = []
    var town: Town?
    var isWorking = true
    private(set) var questions = 0
    func towns(named name: String) async throws -> [Town] { known }
    @MainActor func model(_ presence: PresenceModel) -> WeatherModel {
        presence.settings.town = town
        return WeatherModel(presence: presence, finder: self) { [self] _, _ in
            questions += 1
            let steps = (0..<30).map { hour in
                WeatherStep(
                    at: Date.now.addingTimeInterval(Double(hour) * 3600 - 60).timestamp, sky: hour == 3 ? .rain : .clear, isNight: false, celsius: 20)
            }
            return .sample(steps: isWorking ? steps : [])
        }
    }
}

private final class MemorySecrets: SecretStore, @unchecked Sendable {
    var items: [String: String] = [:]
    func contains(_ name: String) -> Bool { items[name] != nil }
    func read(_ name: String) -> String? { items[name] }
    func save(_ secret: String, for name: String) { items[name] = secret }
    func delete(_ name: String) { items[name] = nil }
}

private func assistant(_ agenda: MemoryAgenda, hearing words: [String] = []) -> AssistantModel { assistant(agenda, voice: ScriptedVoice(words)) }

private func assistant(
    _ agenda: MemoryAgenda, voice: ScriptedVoice, tools: FakeTools = FakeTools(), speech output: QuietVoice? = nil,
    recorder: FakeRecorder = FakeRecorder(), mixer: FakeMixer = FakeMixer(), library: FakeLibrary = FakeLibrary(), saved: [SavedMusic] = [],
    browser: FakeBrowser = FakeBrowser(), weather: FakeWeather = FakeWeather(), reasoner: FakeReasoner = FakeReasoner(),
    player: SilentPlayer = SilentPlayer()
)
    -> AssistantModel
{
    let core = KaleidoCore(host: QuietHost())
    let presence = PresenceModel(core: core), music = MusicModel(core: core, player: player, artwork: ShyArtwork())
    presence.settings.speech.enabled = output != nil
    presence.settings.savedMusic = saved
    return AssistantModel(
        core: core, presence: presence, day: DayModel(core: core, store: agenda),
        music: music, library: LibraryModel(presence: presence, library: library),
        timer: TimerModel(core: core), brain: BrainModel(core: core, presence: presence, secrets: MemorySecrets(), local: reasoner), tools: tools,
        browser: browser,
        reasoner: reasoner,
        copied: { nil },
        voice: voice,
        speech: SpeechModel(core: core, presence: presence, music: music, output: output ?? QuietVoice(), library: output ?? QuietVoice()),
        calls: CallModel(core: core, presence: presence, secrets: MemorySecrets()), recording: RecordingModel(recorder: recorder),
        studio: StudioModel(presence: presence, secrets: MemorySecrets()), mixer: MixerModel(mixer: mixer),
        desktop: DesktopModel(presence: presence, tools: tools), chat: ChatModel(core: core, presence: presence) { _, _ in NSObject() },
        weather: weather.model(presence))
}

@Test func theWeatherIsToldOnlyForTheChosenTown() async {
    let without = FakeWeather(), model = assistant(MemoryAgenda(), voice: ScriptedVoice([]), weather: without)
    model.input = "qué clima hace"
    await model.submit()
    #expect(model.feedback?.isProblem == true && without.questions == 0 && !model.showsWeather)

    let weather = FakeWeather()
    weather.town = Town(name: "Nowhere", latitude: 0, longitude: 0)
    let other = assistant(MemoryAgenda(), voice: ScriptedVoice([]), weather: weather)
    for _ in 0..<2 {
        other.input = "qué clima hace"
        await other.submit()
        #expect(other.showsWeather && other.feedback?.text.contains("Nowhere") == true)
    }
    #expect(weather.questions == 1)
}

@Test func aTownIsChosenWhenSeveralShareItsName() async {
    let fake = FakeWeather(), presence = PresenceModel(core: KaleidoCore(host: QuietHost())), model = fake.model(presence)
    await model.find("nowhere")
    #expect(model.search == .missing)
    fake.known = [Town(name: "A", latitude: 1, longitude: 1), Town(name: "B", latitude: 2, longitude: 2)]
    await model.find("nowhere")
    #expect(model.search == .found(fake.known) && model.town == nil)
    fake.known.removeLast()
    await model.find("nowhere")
    #expect(model.town?.name == "A" && fake.questions == 0)
}

@Test func nothingIsWrittenBeforeConfirming() async {
    let agenda = MemoryAgenda()
    let model = assistant(agenda)
    model.input = "recuérdame mañana a las 9 pagar la luz"
    await model.submit()
    #expect(model.pending != nil)
    #expect(await agenda.todos.isEmpty)
    await model.confirm()
    #expect(await agenda.todos.map(\.title) == ["Pagar la luz"])
    #expect(model.pending == nil && model.input.isEmpty)
}

@Test func aDeniedPermissionKeepsTheRequest() async {
    let agenda = MemoryAgenda(granted: false)
    let model = assistant(agenda)
    model.input = "recuérdame comprar leche"
    await model.submit()
    await model.confirm()
    #expect(model.feedback?.isProblem == true)
    #expect(model.pending != nil && !model.input.isEmpty)
}

@Test func aMissingPlayerIsReported() async {
    let model = assistant(MemoryAgenda())
    model.input = "pausa"
    await model.submit()
    #expect(model.feedback?.isProblem == true)
    #expect(model.feedback?.text.isEmpty == false)
}

@Test func speechBecomesAProposalNotAnAction() async {
    let agenda = MemoryAgenda()
    let model = assistant(agenda, hearing: ["recuérdame", "recuérdame comprar leche"])
    await model.listen()
    #expect(model.pending == .createReminder(title: "Comprar leche", when: nil, repeats: nil))
    #expect(await agenda.todos.isEmpty)
    #expect(!model.isListening)
}

@Test func aDoubleReturnDoesNotSave() async {
    let agenda = MemoryAgenda()
    let model = assistant(agenda)
    model.input = "recuérdame comprar leche"
    await model.pressReturn()
    await model.pressReturn()
    #expect(model.pending != nil)
    #expect(await agenda.todos.isEmpty)
}

@Test func leavingWhileDictatingRunsNothing() async {
    let voice = ScriptedVoice(["pon un temporizador de 5 minutos"])
    let model = assistant(MemoryAgenda(), voice: voice)
    voice.onStart = { model.stopListening() }
    await model.listen()
    #expect(model.feedback == nil && model.pending == nil && !model.isListening)
}

@Test func newsSurvivesClosingTheIsland() {
    let notices = NoticesModel(core: KaleidoCore(host: QuietHost()))
    notices.post(.timerFinished, source: "timer")
    notices.post(.agentFinished, source: "s1", subject: "shop")
    notices.markSeen()
    #expect(notices.all.count == 2 && !notices.hasUnseen)
    notices.dismiss(notices.all[0])
    #expect(notices.all.map(\.kind) == [.timerFinished])
}

@Test func aQuestionWithoutAModelOffersWaysToAnswer() async {
    let model = assistant(MemoryAgenda())
    model.input = "¿cuál es la capital de Francia?"
    await model.submit()
    #expect(model.unanswered == "¿cuál es la capital de Francia?" && !model.isWorking)
    #expect(model.cancel() && model.unanswered == nil)
}

@Test func thisMacAnswersWithoutAKey() async throws {
    let core = KaleidoCore(host: QuietHost()), presence = PresenceModel(core: core)
    let brain = BrainModel(core: core, presence: presence, secrets: MemorySecrets(), local: FakeReasoner([nil]))
    #expect(brain.isReady && brain.host == nil && !brain.hasKey)
    #expect(try await brain.ask(Question(text: "why?", copied: nil, byVoice: false, shape: .words)) == .say(text: "Here: why?", aloud: false))
    brain.settings.provider = .off
    #expect(!brain.isReady)
}

@Test func aKeyBelongsToOneHostAndNeverToTheSettings() {
    let core = KaleidoCore(host: QuietHost()), presence = PresenceModel(core: core), secrets = MemorySecrets()
    secrets.items = ["api.openai.com": "sk-secret"]
    let brain = BrainModel(core: core, presence: presence, secrets: secrets, local: FakeReasoner())
    #expect(!brain.isReady)
    brain.settings.provider = .compatible
    brain.settings.compatibleModel = "any"
    #expect(brain.isReady)
    brain.settings.address = "https://example.com/v1"
    #expect(!brain.hasKey && !brain.isReady)
    brain.settings.provider = .claude
    #expect(brain.host == "api.anthropic.com" && !brain.isReady)
    #expect(!"\(presence.settings)".contains("sk-secret"))
}

@Test func lettingGoSendsWhatWasHeard() async {
    let voice = ScriptedVoice(["recuérdame comprar leche"]), model = assistant(MemoryAgenda(), voice: voice)
    var finished = 0
    voice.onFinish = { finished += 1 }
    voice.onStart = { model.release() }
    await model.listen(holding: true)
    #expect(finished > 0 && !model.isHolding && !model.isListening)
    #expect(model.pending != nil)
}

@Test func aNoteWaitsForAYes() async {
    let tools = FakeTools(), model = assistant(MemoryAgenda(), voice: ScriptedVoice(), tools: tools)
    model.input = "anota comprar pan"
    await model.submit()
    #expect(model.pending != nil)
    #expect(await tools.ran.isEmpty)
    await model.confirm()
    #expect(await tools.ran == [.createNote(text: "Comprar pan")])
}

@Test func resultsAndMissingAppsAreShown() async {
    let model = assistant(MemoryAgenda())
    model.input = "cuánto es 15% de 340"
    await model.submit()
    #expect(model.answer == "51" && model.feedback == nil)
    model.input = "abre Nadie"
    await model.submit()
    #expect(model.feedback?.isProblem == true && model.answer == nil)
    model.input = "resume lo que copié"
    await model.submit()
    #expect(model.feedback?.isProblem == true && model.unanswered == nil)
}

@Test func everyExampleIsUnderstood() {
    let core = KaleidoCore(host: QuietHost())
    for ability in Ability.all { #expect(core.interpret(input: ability.example) != .unknown, "\(ability.example)") }
}

/// Every example on the help card must work as written, in every language.
@Test func helpExamplesAreUnderstood() throws {
    struct Text: Decodable {
        let value: String?
        init(from decoder: any Decoder) throws { value = try? decoder.singleValueContainer().decode(String.self) }
    }
    let folder = URL(filePath: #filePath).deletingLastPathComponent().appending(path: "../../../../locale/languages").standardized
    let core = KaleidoCore(host: QuietHost())
    for language in appLanguages() {
        let file = folder.appending(path: "\(language.code)/interface.json")
        let texts = try JSONDecoder().decode([String: Text].self, from: Data(contentsOf: file))
        for ability in Ability.all {
            let phrase = try #require(texts[ability.example]?.value, "\(language.code): \(ability.example)")
            let isUnderstood =
                switch core.interpret(input: phrase) {
                case .unknown, .incomplete: false
                default: true
                }
            #expect(isUnderstood, "\(language.code): \(phrase)")
        }
    }
}

/// A habit is a reminder that comes back, and it also waits for a yes.
@Test func aHabitIsSavedAsARepeatingReminder() async {
    let agenda = MemoryAgenda(), model = assistant(agenda)
    model.input = "recuérdame tomar agua cada día a las 9"
    await model.submit()
    #expect(await agenda.habits.isEmpty)
    await model.confirm()
    #expect(await agenda.habits == ["Tomar agua": .daily])
}

/// The welcome writes its greeting by hand in every language with commands. The others may show it in type.
@Test func everyGreetingCanBeHandwritten() throws {
    let folder = URL(filePath: #filePath).deletingLastPathComponent().appending(path: "../../../../locale/languages").standardized
    for language in appLanguages() where language.hasCommands {
        let file = folder.appending(path: "\(language.code)/interface.json")
        let texts = try #require(JSONSerialization.jsonObject(with: Data(contentsOf: file)) as? [String: Any])
        let greeting = try #require(texts["Hello"] as? String, "\(language.code)")
        #expect(Handwriting(greeting) != nil, "\(language.code): \(greeting)")
    }
}

/// The text field reports text written by voice as if it were typed.
@Test func aLateFieldChangeKeepsTheProposal() async {
    let model = assistant(MemoryAgenda(), voice: ScriptedVoice())
    model.input = "anota comprar pan"
    await model.submit()
    model.edited()
    #expect(model.pending != nil)
    model.input = "anota comprar leche"
    model.edited()
    #expect(model.pending == nil)
}

@Test func longTitlesEndBetweenWords() {
    #expect("Creepypasta - Lo siento profesor, no lo hice".shortened(to: 30) == "Creepypasta - Lo siento…")
    #expect("Short title".shortened(to: 30) == "Short title")
    #expect("Supercalifragilisticexpialidocious".shortened(to: 10) == "Supercalif…")
}

@Test func aDoubtAboutAnAppIsAsked() async {
    let tools = FakeTools(), model = assistant(MemoryAgenda(), voice: ScriptedVoice(), tools: tools)
    model.input = "abre Chrome"
    await model.submit()
    #expect(model.choices.map(\.name) == ["Google Chrome", "Chrome Beta"] && model.needsRoom)
    await model.choose(model.choices[1])
    #expect(model.choices.isEmpty && model.feedback?.isProblem == false)
    #expect(await tools.ran.last == .openApp(name: "Chrome Beta", role: nil))
}

@Test func onlyASpokenQuestionIsAnsweredOutLoud() async {
    let output = QuietVoice(), typed = assistant(MemoryAgenda(), voice: ScriptedVoice(), speech: output)
    typed.input = "cuánto es 15% de 340"
    await typed.submit()
    for _ in 0..<20 { await Task.yield() }
    #expect(output.said.isEmpty)

    let model = assistant(MemoryAgenda(), voice: ScriptedVoice(["cuánto es 15% de 340"]), speech: output)
    await model.listen()
    for _ in 0..<200 where output.said.isEmpty { await Task.yield() }
    #expect(output.said == ["51."] && model.isSpeaking)
    // The first Escape silences and keeps the text; the next one closes it.
    #expect(model.cancel() && model.answer == "51")
    for _ in 0..<200 where model.isSpeaking { await Task.yield() }
    #expect(!model.isSpeaking && model.cancel() && model.answer == nil)
}

@Test func copiedTextsNeedPermission() {
    let core = KaleidoCore(host: QuietHost()), source = FakeClipboard()
    let clips = ClipsModel(core: core, presence: PresenceModel(core: core), source: source)
    source.texts = [CopiedText(text: "before", isSecret: false)]
    clips.tick()
    #expect(clips.items.isEmpty)
    clips.isOn = true
    source.texts = [CopiedText(text: "", isSecret: true), CopiedText(text: "after", isSecret: false)]
    clips.tick()
    clips.tick()
    #expect(clips.items.map(\.text) == ["after"])
    clips.isOn = false
    #expect(clips.items.isEmpty)
}

@Test func aCallWithoutDiscordExplainsWhatIsMissing() async {
    let model = assistant(MemoryAgenda())
    model.input = "mute me on Discord"
    await model.submit()
    #expect(model.feedback?.isProblem == true)
}

@Test func theShelfKeepsFilesOnceAndForgetsMissingOnes() {
    let shelf = ShelfModel(), hosts = URL(filePath: "/etc/hosts"), gone = URL(filePath: "/nowhere/file")
    #expect(!shelf.add([URL(string: "https://example.com")!]))
    #expect(shelf.add([hosts, gone]) && shelf.add([hosts]))
    #expect(shelf.files == [hosts, gone])
    shelf.refresh()
    #expect(shelf.files == [hosts])
}

@Test func recordingStartsAndEndsByAsking() async {
    let recorder = FakeRecorder()
    let model = assistant(MemoryAgenda(), voice: ScriptedVoice(), recorder: recorder)
    model.input = "deja de grabar"
    await model.submit()
    #expect(model.feedback?.isProblem == true)
    model.input = "graba la pantalla"
    await model.submit()
    #expect(recorder.isRecording && model.feedback == nil)
    model.input = "stop recording"
    await model.submit()
    #expect(!recorder.isRecording)
}

@Test func goingLiveWaitsForAYes() async {
    let model = assistant(MemoryAgenda())
    model.input = "go live"
    await model.submit()
    #expect(model.pending == .studio(action: .startStream))
    await model.confirm()
    #expect(model.feedback?.isProblem == true)
}

@Test func aFinishedRecordingIsHandedOver() async {
    let recorder = FakeRecorder(), model = RecordingModel(recorder: recorder)
    var files: [URL] = []
    model.onFile = { files.append($0) }
    recorder.accepts = false
    #expect(await model.start() == nil && model.startedAt == nil)
    recorder.accepts = true
    #expect(await model.start() == nil && model.startedAt != nil)
    await model.stop()
    #expect(files.count == 1 && model.startedAt == nil)
}

@Test func songsAreLookedUpOnlyAfterAYesAndOnce() async throws {
    let presence = PresenceModel(core: KaleidoCore(host: QuietHost()))
    let asked = Mutex(0)
    let model = LyricsModel(presence: presence) { _ in
        asked.withLock { $0 += 1 }
        return Lyrics(lines: [LyricLine(at: 1, text: "one"), LyricLine(at: 5, text: "two")], isTimed: true)
    }
    func song(_ title: String, app: String = "com.spotify.client", kind: MediaKind = .player) -> NowPlaying {
        let reading = MediaReading(appId: app, title: title, artist: "Nobody", isPlaying: true, duration: 100, position: 0, measuredAt: 0)
        return NowPlaying(kind: kind, reading: reading)
    }
    model.isOpen = true
    model.follow(song("A"))
    #expect(model.canSearch && model.state == .idle)
    model.isAllowed = true
    model.follow(song("Video", app: "com.apple.Safari", kind: .browser))
    #expect(!model.canSearch && model.state == .idle)
    for title in ["A", "B", "A"] {
        model.follow(song(title))
        for _ in 0..<100 where model.line(at: 6) == nil { try await Task.sleep(for: .milliseconds(10)) }
        #expect(model.line(at: 6) == 1 && model.line(at: 0) == nil)
    }
    #expect(asked.withLock { $0 } == 2)
}

@Test func oneAppChangesItsVolumeAndAFailureLeavesItAsItWas() async {
    let mixer = FakeMixer()
    let model = assistant(MemoryAgenda(), voice: ScriptedVoice(), mixer: mixer)
    model.input = "baja Spotify al 30%"
    await model.submit()
    #expect(mixer.volumes == ["a": 0.3])
    model.input = "mute Safari"
    await model.submit()
    #expect(mixer.volumes == ["a": 0.3, "b": 0])
    model.input = "mute Podcasts"
    await model.submit()
    #expect(model.feedback?.isProblem == true && mixer.volumes.count == 2)
    mixer.isSilent = true
    let panel = MixerModel(mixer: mixer)
    await panel.set(20, for: mixer.apps[0])
    #expect(panel.volume(of: mixer.apps[0]) == 100 && panel.problem != nil)
}

@Test func theChatIsReadOnlyWhileItIsOnScreen() async throws {
    let core = KaleidoCore(host: QuietHost()), presence = PresenceModel(core: core)
    let line = ChatMessage(id: "1", login: "ana", author: "Ana", color: 0, text: "hi")
    var asked: [String] = []
    let chat = ChatModel(core: core, presence: presence) { channel, listener in
        asked.append(channel)
        listener.chatChanged(messages: [line])
        return NSObject()
    }
    chat.tick(isLive: true)
    #expect(!chat.isOpen && chat.show(true) != nil)
    #expect(!chat.use(channel: "not a channel") && chat.use(channel: "https://twitch.tv/Someone"))
    chat.tick(isLive: false)
    #expect(asked.isEmpty)
    chat.tick(isLive: true)
    for _ in 0..<100 where chat.messages.isEmpty { try await Task.sleep(for: .milliseconds(10)) }
    #expect(asked == ["someone"] && chat.messages == [line] && chat.link == .on)
    chat.tick(isLive: false)
    #expect(!chat.isOpen && chat.messages.isEmpty && chat.link == .off)
}

@Test func aThemeIsChosenByAskingForIt() async {
    let model = assistant(MemoryAgenda())
    model.input = "pon el tema océano"
    await model.submit()
    #expect(model.feedback?.isProblem == false)
}

@Test func controlsAreReadOnlyWhileVisible() async {
    let controls = FakeControls(), tools = FakeTools(), model = ControlsModel(controls: controls, tools: tools)
    model.tick()
    #expect(controls.reads == 0)
    model.isVisible = true
    #expect(model.state.isWiFiOn == true)
    await model.run(.setWifi(on: false))
    await model.set(volume: 0.8)
    #expect(await tools.ran == [.setWifi(on: false), .mute(on: false)])
    model.isVisible = false
    let reads = controls.reads
    model.tick()
    #expect(controls.reads == reads)
}

@Test func theMicrophoneKeyFlipsItAndSaysHowItEnded() async {
    let controls = FakeControls(), tools = FakeTools(), model = ControlsModel(controls: controls, tools: tools)
    #expect(isProblem(outcome: await model.toggleMicrophone()))
    controls.state.isMicrophoneMuted = false
    #expect(!isProblem(outcome: await model.toggleMicrophone()))
    controls.state.isMicrophoneMuted = true
    #expect(!isProblem(outcome: await model.toggleMicrophone()))
    #expect(await tools.ran == [.muteMicrophone(on: true), .muteMicrophone(on: false)])
}

@Test func aWidgetIsAddedByAskingAndMoved() async {
    let presence = PresenceModel(core: KaleidoCore(host: QuietHost())), desktop = DesktopModel(presence: presence, tools: FakeTools())
    #expect(desktop.widgets.isEmpty)
    desktop.set(.clock, on: true)
    #expect(desktop.has(.clock))
    desktop.move(.clock, to: CGPoint(x: 203, y: 100))
    #expect(desktop.widgets.first?.x == 208)
    desktop.set(.clock, on: false)
    #expect(desktop.widgets.isEmpty)
    #expect(!desktop.use(file: URL(filePath: "/tmp/notes.txt")) && desktop.wallpaper == .system)
    #expect(desktop.use(file: URL(filePath: "/tmp/Rain.MP4")) && desktop.wallpaper == .movie("/tmp/Rain.MP4"))
}

@Test func aFailedVoiceDownloadIsExplained() async {
    let core = KaleidoCore(host: QuietHost()), voice = QuietVoice(), presence = PresenceModel(core: core)
    let model = SpeechModel(
        core: core, presence: presence, music: MusicModel(core: core, player: SilentPlayer(), artwork: ShyArtwork()), output: voice, library: voice)
    func finish() async { while model.progress != nil { await Task.yield() } }
    voice.failure = .damaged
    model.install("two")
    await finish()
    #expect(model.problem != nil && !model.packs[1].isInstalled)
    voice.failure = nil
    model.install("two")
    await finish()
    #expect(model.problem == nil && model.packs.map(\.isInstalled) == [false, true])
    model.uninstall("two")
    #expect(!model.packs[1].isInstalled)
}

private final class StubUpdater: AppUpdater {
    let version = "1.0.0"
    var update: AppUpdate? = AppUpdate(version: "1.1.0", notes: nil, size: 5)
    var failure: AppUpdateError?
    private(set) var checks = 0, installs = 0

    func check() async throws -> AppUpdate? {
        checks += 1
        if let failure { throw failure }
        return update
    }
    func install(progress: @escaping @MainActor (Double) -> Void) async throws {
        installs += 1
        if let failure { throw failure }
    }
    func relaunch() {}
}

@Test func anUpdateIsOnlyInstalledAfterAClick() async throws {
    let updater = StubUpdater(), model = UpdatesModel(presence: PresenceModel(core: KaleidoCore(host: QuietHost())), updater: updater)
    let start = Date(timeIntervalSince1970: 0)
    model.tick(now: start)
    #expect(updater.checks == 0)
    model.checksDaily = true
    updater.failure = .unreachable
    model.tick(now: start)
    try await settle { updater.checks == 1 }
    #expect(model.problem == nil)
    updater.failure = nil
    model.tick(now: start.addingTimeInterval(3600))
    #expect(updater.checks == 1)
    model.tick(now: start.addingTimeInterval(90000))
    try await settle { model.waiting != nil }
    #expect(updater.installs == 0)
    updater.failure = .damaged
    model.install()
    try await settle { model.problem != nil }
    #expect(model.stage == .available(try #require(updater.update)))
    updater.failure = nil
    model.install()
    try await settle { model.stage != .available(AppUpdate(version: "1.1.0", notes: nil, size: 5)) && updater.installs == 2 }
    #expect(model.problem == nil)
}

/// Lets background work go on until something is true.
private func settle(_ isDone: () -> Bool) async throws {
    for _ in 0..<200 where !isDone() { try await Task.sleep(for: .milliseconds(10)) }
    try #require(isDone())
    try await Task.sleep(for: .milliseconds(20))
}

/// The names of agent sessions can be whole sentences.
@Test func aLongNameNeverStretchesTheClosedIsland() {
    func width(_ name: String) -> CGFloat {
        NSHostingView(rootView: Capped(width: 220) { ZStack { Label(name, systemImage: "checkmark").lineLimit(1) } }.fixedSize()).fittingSize.width
    }
    #expect(width("Fix") < 100)
    #expect((150...220).contains(width(String(repeating: "Refactor the settings window ", count: 8))))
}

@Test func countingGoesOnUntilStopped() async {
    let output = QuietVoice(), model = assistant(MemoryAgenda(), voice: ScriptedVoice(), speech: output)
    model.input = "cuéntame del 1 al 100"
    await model.submit()
    for _ in 0..<200 where output.said.isEmpty { await Task.yield() }
    #expect(output.said == ["uno"] && model.answer == "1" && model.isSpeaking)
    #expect(model.cancel() && !model.isSpeaking)
    for _ in 0..<50 { await Task.yield() }
    #expect(output.said == ["uno"])
}

@Test func anEndlessCountIsOnlyStarted() async {
    let output = QuietVoice(), model = assistant(MemoryAgenda(), voice: ScriptedVoice(), speech: output)
    model.input = "cuéntame del 1 al millón"
    await model.submit()
    #expect(model.answer?.contains("1, 2, 3, 4, 5, 6, 7, 8, 9, 10…") == true && model.answer?.contains(1_000_000.formatted()) == true)
    #expect(model.feedback == nil)
}

@Test func musicIsPlayedByItsName() async {
    let library = FakeLibrary(), gym = SavedMusic(uri: "spotify:playlist:37i9dQZF1DXcBWIGoYBM5M", title: "Gym 2026", cover: "")
    let model = assistant(MemoryAgenda(), voice: ScriptedVoice(), library: library, saved: [gym])
    for request in ["pon mi playlist de gym", "pon la playlist para dormir", "pon la canción Luna Azul", "pon la canción Nada en Spotify"] {
        model.input = request
        await model.submit()
    }
    #expect(await library.played == [gym.uri, "p1", "s1"])
    #expect(await library.searched == ["Nada"])
    #expect(model.answer?.contains("Spotify") == true)
}

@Test func aPastedLinkIsKept() async throws {
    let presence = PresenceModel(core: KaleidoCore(host: QuietHost()))
    let model = LibraryModel(presence: presence, library: FakeLibrary()) { SavedMusic(uri: $0, title: "Gym", cover: "") }
    model.query = "https://open.spotify.com/playlist/37i9dQZF1DXcBWIGoYBM5M?si=1"
    #expect(model.query.isEmpty && model.arriving == 1)
    for _ in 0..<100 where model.arriving > 0 { try await Task.sleep(for: .milliseconds(5)) }
    #expect(model.saved.map(\.title) == ["Gym"])
    model.remove(model.saved[0])
    #expect(presence.settings.savedMusic.isEmpty)
}

@Test func severalThingsAreDoneInOrder() async {
    let browser = FakeBrowser(), player = SilentPlayer()
    player.failure = nil
    let model = assistant(MemoryAgenda(), voice: ScriptedVoice(), browser: browser, player: player)
    model.input = "shuffle the music on spotify and then open a new tab in chrome and then close the tab"
    await model.submit()
    #expect(player.sent.count == 1 && player.sent.first?.1 == .spotify)
    // Closing a tab waits for a yes; what came before does not.
    #expect(await browser.ran == [.newTab])
    #expect(model.pending != nil)
    await model.confirm()
    #expect(await browser.ran == [.newTab, .closeTab])
}

@Test func whatABrowserRefusesStopsTheRest() async {
    let browser = FakeBrowser()
    let model = assistant(MemoryAgenda(), voice: ScriptedVoice(), browser: browser)
    model.input = "go back a page in safari and then open a new tab"
    await model.submit()
    #expect(model.feedback?.isProblem == true && model.feedback?.text.contains("Safari") == true)
    #expect(await browser.ran.isEmpty)
}

@Test func theSongIsNamed() async {
    let player = SilentPlayer(), model = assistant(MemoryAgenda(), voice: ScriptedVoice(), player: player)
    model.input = "what song is this"
    await model.submit()
    #expect(model.feedback?.isProblem == true)
    player.onChange?(
        MediaReading(appId: "com.spotify.client", title: "One", artist: "Nobody", isPlaying: true, duration: 10, position: 0, measuredAt: 0))
    model.input = "what song is this"
    await model.submit()
    #expect(model.feedback?.text == "One · Nobody")
}

@Test func theCoverIsReadOnlyAfterTheUserAgrees() async throws {
    let image = NSImage(size: NSSize(width: 2, height: 2), flipped: false) { rect in
        NSColor.red.setFill()
        rect.fill()
        return true
    }
    let player = SilentPlayer(),
        model = MusicModel(core: KaleidoCore(host: QuietHost()), player: player, artwork: ShyArtwork(picture: image.tiffRepresentation))
    player.onChange?(
        MediaReading(appId: "com.spotify.client", title: "One", artist: "Nobody", isPlaying: true, duration: 10, position: 0, measuredAt: 0))
    for _ in 0..<100 where model.coverAccess != .notAsked { try await Task.sleep(for: .milliseconds(10)) }
    #expect(model.coverAccess == .notAsked && model.cover == nil && !model.isFindingCover)
    await model.allowCover()
    #expect(model.coverAccess == .granted && model.cover != nil && !model.isFindingCover)
}

@Test func aLooseRequestIsThoughtOverBeforeActing() async {
    let agenda = MemoryAgenda(),
        reasoner = FakeReasoner([
            [["a reminder", "create_reminder"]], [["comprar croquetas", "none", "none", "none", "none", "none", "none", "never"]],
        ])
    let model = assistant(agenda, voice: ScriptedVoice(), reasoner: reasoner)
    model.input = "se me va a olvidar comprar croquetas"
    await model.submit()
    #expect(model.pending == .createReminder(title: "Comprar croquetas", when: nil, repeats: nil))
    #expect(await agenda.todos.isEmpty)
}

@Test func aModelThatFailsIsNotReplacedByTheWords() async {
    let model = assistant(MemoryAgenda(), voice: ScriptedVoice(), reasoner: FakeReasoner([nil]))
    model.input = "recuérdame por favor comprar pan"
    await model.submit()
    #expect(model.pending == nil && model.answer != nil && !model.isThinking)
}
