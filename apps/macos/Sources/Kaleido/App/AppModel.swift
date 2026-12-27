import AppKit
import KaleidoCore
import KaleidoInfrastructure
import KaleidoPorts
import Observation

/// Composition root: wires adapters to features.
@Observable
final class AppModel {
    @ObservationIgnored private let core: KaleidoCore
    /// Awake sessions and chat presence.
    let presence: PresenceModel
    /// Events and reminders.
    let day: DayModel
    /// Now playing.
    let music: MusicModel
    /// Words of what plays.
    let lyrics: LyricsModel
    /// Focus timer.
    let timer: TimerModel
    /// Coding agents.
    let agents = AgentsModel()
    /// The model that answers questions.
    let brain: BrainModel
    /// Answers said out loud.
    let speech: SpeechModel
    /// Discord calls.
    let calls: CallModel
    /// Recordings of the screen.
    let recording: RecordingModel
    /// OBS on this Mac.
    let studio: StudioModel
    /// Volume of each app.
    let mixer: MixerModel
    /// Volume, Wi-Fi and other switches.
    let controls: ControlsModel
    /// Widgets and wallpaper.
    let desktop: DesktopModel
    /// Chat of the user's stream.
    let chat: ChatModel
    /// What the browser is downloading.
    let downloads: DownloadsModel
    /// New versions of the app.
    let updates: UpdatesModel
    /// Texts copied lately.
    let clips: ClipsModel
    /// Files left on the island.
    let shelf = ShelfModel()
    /// Text and voice requests.
    let assistant: AssistantModel
    /// News kept until dismissed.
    let notices: NoticesModel
    /// What got done this week.
    let week: WeekModel
    /// Shape and page of the island.
    let island = IslandModel()
    /// What the collapsed island shows.
    private(set) var focus = PillFocus.idle
    /// True once the user asks for their day by voice, until the island shows it.
    @ObservationIgnored var isDayRequested = false
    /// Opens the island without taking the keyboard.
    @ObservationIgnored var onAttention: () -> Void = {}
    /// Closes the island if the user is not using it.
    @ObservationIgnored var onRelax: () -> Void = {}
    /// Called about once per second, after every feature is up to date.
    @ObservationIgnored var onTick: () -> Void = {}
    @ObservationIgnored private var tasks: [Task<Void, Never>] = []
    @ObservationIgnored private var awakeKey: GlobalHotkey?
    @ObservationIgnored private var microphoneKey: GlobalHotkey?
    private static let glance = Duration.seconds(1.8)

    /// Builds every feature and starts the background work.
    init() {
        let adapters = Adapters.current
        core = KaleidoCore(host: MacHost(defaults: adapters.storage))
        notices = NoticesModel(core: core)
        presence = PresenceModel(core: core)
        week = WeekModel(core: core)
        day = DayModel(core: core, store: adapters.agenda)
        music = MusicModel(core: core, player: adapters.player)
        lyrics = LyricsModel(presence: presence, search: adapters.lyrics)
        timer = TimerModel(core: core)
        brain = BrainModel(core: core, presence: presence, secrets: adapters.secrets)
        speech = SpeechModel(core: core, presence: presence, music: music, output: adapters.speech, library: adapters.voiceLibrary)
        calls = CallModel(core: core, presence: presence, secrets: adapters.secrets)
        recording = RecordingModel(recorder: adapters.recorder)
        studio = StudioModel(presence: presence, secrets: adapters.secrets)
        mixer = MixerModel(mixer: adapters.mixer)
        controls = ControlsModel(controls: adapters.controls, tools: adapters.tools)
        desktop = DesktopModel(presence: presence, tools: adapters.tools)
        chat = ChatModel(presence: presence, read: adapters.chat)
        downloads = DownloadsModel(core: core, presence: presence, source: adapters.downloads)
        updates = UpdatesModel(presence: presence, updater: adapters.updater)
        clips = ClipsModel(core: core, presence: presence, source: adapters.clipboard)
        assistant = AssistantModel(
            core: core, presence: presence, day: day, music: music, timer: timer, brain: brain, tools: adapters.tools,
            copied: { NSPasteboard.general.string(forType: .string) }, voice: adapters.voice, speech: speech,
            calls: calls, recording: recording, studio: studio, mixer: mixer, desktop: desktop, chat: chat)
        connect()
        tasks = [
            Task { [weak self] in
                while !Task.isCancelled {
                    self?.tick()
                    try? await Task.sleep(for: .seconds(1), tolerance: .milliseconds(200))
                }
            },
            Task { [day] in await day.watch() },
            Task { [assistant] in await assistant.prepareVoice() },
        ]
    }

    /// Expression that sums up the app's state.
    var mood: MarkMood {
        if assistant.isWorking || assistant.isListening || speech.isSpeaking { return .thinking }
        if !agents.asks.isEmpty || assistant.pending != nil || assistant.feedback?.isProblem == true { return .needsYou }
        if assistant.feedback != nil || notices.flash?.kind == .agentFinished || notices.flash?.kind == .timerFinished { return .happy }
        return presence.isAwake || music.isPlaying || agents.isWorking || island.isExpanded ? .awake : .asleep
    }

    /// Pages on the navigation bar: the ones the user keeps, plus agents while one waits.
    var tabs: [IslandTab] {
        let kept = Set(presence.settings.modules.map(\.tab))
        return IslandTab.allCases.filter { $0 == .assistant || kept.contains($0) || ($0 == .agents && !agents.asks.isEmpty) }
    }

    /// Chooses the page before the island opens: a request first, otherwise where the user left off.
    func prepareToOpen() {
        if !agents.asks.isEmpty { island.show(.agents) } else if let news = notices.flash { island.show(news.tab) }
        if !tabs.contains(island.tab) { island.show(.assistant) }
    }

    /// Goes to the page about what the closed island shows.
    func showFocus() {
        switch focus {
        case .meeting: island.show(.day)
        case .music: island.show(.music)
        case .timer: island.show(.timer)
        case .agentNeedsYou, .agentsWorking: island.show(.agents)
        case .onAir, .call, .downloading: island.show(.assistant)
        case .awake, .idle: break
        }
    }

    private func connect() {
        assistant.onShowDay = { [weak self] in
            self?.isDayRequested = true
            self?.island.show(.day)
        }
        assistant.onShowLyrics = { [weak self] in
            self?.mixer.isOpen = false
            self?.lyrics.isOpen = true
            self?.island.show(.music)
        }
        assistant.onShowMixer = { [weak self] in
            self?.lyrics.isOpen = false
            self?.mixer.isOpen = true
            self?.island.show(.music)
        }
        assistant.onShowControls = { [weak self] in self?.island.show(.presence) }
        assistant.onShowDesktop = { [weak self] in self?.island.requestedSettings = .desktop }
        // A finished recording waits on the island, ready to be dragged somewhere.
        recording.onFile = { [weak self] file in
            self?.shelf.add([file])
            self?.onAttention()
        }
        recording.onProblem = { [weak self] reason in
            self?.assistant.report(problem: reason)
            self?.island.show(.assistant)
            self?.onAttention()
        }
        shelf.onDrag = { [weak self] in self?.onAttention() }
        timer.onFinish = { [weak self] in
            self?.play("Glass")
            self?.notices.post(.timerFinished, source: "timer")
        }
        agents.onAsk = { [weak self] in
            guard let self else { return }
            // Nobody can see the island before the welcome ends, so the terminal must ask.
            guard island.isPresent else { return agents.returnToTerminal() }
            play("Funk")
            onAttention()
        }
        agents.onClear = { [weak self] in self?.onRelax() }
        agents.onStatus = { [weak self] session in
            guard let self else { return }
            switch session.status {
            case .finished:
                week.record(.agent)
                notices.post(.agentFinished, source: session.id, subject: session.name, detail: session.detail)
            case .failed: notices.post(.agentFailed, source: session.id, subject: session.name)
            case .inTerminal: notices.post(.agentWaitsInTerminal, source: session.id, subject: session.name, detail: session.detail)
            case .idle, .working, .needsYou: notices.resolve(source: session.id)
            }
        }
        agents.start()
    }

    private func play(_ sound: String) {
        if presence.settings.sounds { NSSound(named: sound)?.play() }
    }

    /// Opens on Today once a day, when the user first shows up.
    private func greet() {
        guard island.isPresent, !island.isExpanded, tabs.contains(.day), agents.asks.isEmpty, core.takeBrief() else { return }
        island.show(.day)
        onAttention()
    }

    private func listenForAwakeKey() {
        guard presence.settings.awakeShortcut != (awakeKey != nil) else { return }
        awakeKey = presence.settings.awakeShortcut ? GlobalHotkey(.a, down: { [presence] in presence.toggle() }) : nil
    }

    private func listenForMicrophoneKey() {
        guard presence.settings.microphoneShortcut != (microphoneKey != nil) else { return }
        microphoneKey = nil
        guard presence.settings.microphoneShortcut else { return }
        microphoneKey = GlobalHotkey(.m, down: { [weak self] in Task { await self?.toggleMicrophone() } })
    }

    /// Shows the result for a moment: a microphone must never be on without the user knowing.
    private func toggleMicrophone() async {
        assistant.report(await controls.toggleMicrophone())
        guard island.isPresent, !island.isExpanded else { return }
        island.show(.assistant)
        onAttention()
        try? await Task.sleep(for: Self.glance)
        onRelax()
    }

    private func tick() {
        agents.refresh()
        core.setAgentsWorking(working: agents.isWorking)
        presence.tick()
        timer.tick()
        day.tick()
        week.refresh()
        clips.tick()
        updates.tick()
        downloads.tick()
        shelf.refresh()
        calls.tick()
        studio.tick()
        chat.tick(isLive: studio.state.isLive)
        mixer.tick()
        controls.tick()
        desktop.tick()
        onTick()
        lyrics.follow(music.media)
        core.setOnAir(onAir: recording.startedAt != nil || studio.state.isRecording || studio.state.isLive)
        greet()
        listenForAwakeKey()
        listenForMicrophoneKey()
        let next = core.focus(agentNeedsYou: !agents.asks.isEmpty)
        if next != focus { focus = next }
    }
}
