import Foundation
import KaleidoCore
import KaleidoPorts
import Observation

/// Result of a request, shown under the text field.
struct Feedback: Equatable {
    /// Sentence for the user.
    var text: String
    /// True when something is missing or failed.
    var isProblem = false
}

/// Understands requests and carries them out after confirmation.
@Observable
final class AssistantModel {
    /// Text being typed or dictated.
    var input = ""
    /// Request waiting for a yes.
    private(set) var pending: Command?
    /// Result of the last request.
    private(set) var feedback: Feedback?
    /// What the model answered, in Markdown.
    private(set) var answer: String?
    /// Files found by the last search.
    private(set) var files: [URL] = []
    /// Apps that fit a name; the user chooses one.
    private(set) var choices: [AppChoice] = []
    /// True while the texts copied lately are on screen.
    private(set) var showsClips = false
    /// True while the list of abilities is on screen.
    private(set) var showsHelp = false
    /// A request that no command covers and no model can answer yet.
    private(set) var unanswered: String?
    /// True while a request is being carried out.
    private(set) var isWorking = false
    /// True while the model writes its answer.
    private(set) var isThinking = false
    /// True while the microphone is on.
    private(set) var isListening = false
    /// True while the user keeps a key or the button down to talk.
    private(set) var isHolding = false
    /// True while the user talks in the floating window instead of the island.
    private(set) var isApart = false
    /// Recent loudness, oldest first, from 0 to 1.
    private(set) var levels = [Float](repeating: 0, count: 24)
    /// Called when the user asks for today's agenda.
    @ObservationIgnored var onShowDay: () -> Void = {}
    /// Called when the user asks for the words of the song.
    @ObservationIgnored var onShowLyrics: () -> Void = {}
    /// Called when the user asks for the volume of each app.
    @ObservationIgnored var onShowMixer: () -> Void = {}
    /// Called when the user asks for the quick controls.
    @ObservationIgnored var onShowControls: () -> Void = {}
    /// Called when the user asks to choose widgets or a wallpaper.
    @ObservationIgnored var onShowDesktop: () -> Void = {}
    /// Called with the words once the user has finished talking.
    @ObservationIgnored var onHeard: () -> Void = {}

    @ObservationIgnored private let core: KaleidoCore
    @ObservationIgnored private let presence: PresenceModel
    @ObservationIgnored private let day: DayModel
    @ObservationIgnored private let music: MusicModel
    @ObservationIgnored private let timer: TimerModel
    @ObservationIgnored private let brain: BrainModel
    @ObservationIgnored private let tools: any SystemTools
    @ObservationIgnored private let copied: () -> String?
    @ObservationIgnored private let voice: any VoiceInput
    @ObservationIgnored private let speech: SpeechModel
    @ObservationIgnored private let calls: CallModel
    @ObservationIgnored private let recording: RecordingModel
    @ObservationIgnored private let studio: StudioModel
    @ObservationIgnored private let mixer: MixerModel
    @ObservationIgnored private let desktop: DesktopModel
    @ObservationIgnored private let chat: ChatModel
    @ObservationIgnored private var isSpoken = false
    @ObservationIgnored private var thought = 0
    @ObservationIgnored private var submitted: String?
    @ObservationIgnored private var cleanup: Task<Void, Never>?
    @ObservationIgnored private var proposedAt = ContinuousClock.now
    @ObservationIgnored private var discardsSpeech = false
    private static let silence = Duration.seconds(1.6)
    private static let patience = Duration.seconds(8)
    private static let longestCopy = 20_000
    private static let longestHold = Duration.seconds(60)

    /// Connects the features the assistant can act on.
    init(
        core: KaleidoCore, presence: PresenceModel, day: DayModel, music: MusicModel, timer: TimerModel, brain: BrainModel, tools: any SystemTools,
        copied: @escaping () -> String?, voice: any VoiceInput, speech: SpeechModel, calls: CallModel, recording: RecordingModel, studio: StudioModel,
        mixer: MixerModel, desktop: DesktopModel, chat: ChatModel
    ) {
        self.core = core
        self.presence = presence
        self.day = day
        self.music = music
        self.timer = timer
        self.brain = brain
        self.tools = tools
        self.copied = copied
        self.voice = voice
        self.speech = speech
        self.calls = calls
        self.recording = recording
        self.studio = studio
        self.mixer = mixer
        self.desktop = desktop
        self.chat = chat
    }

    /// True when the result does not fit in the closed island.
    var needsRoom: Bool {
        pending != nil || answer != nil || unanswered != nil || !files.isEmpty || !choices.isEmpty || showsHelp || showsClips
            || feedback?.isProblem == true
    }

    /// True while an answer is being said out loud.
    var isSpeaking: Bool { speech.isSpeaking }

    /// Tells the user about something that went wrong later.
    func report(problem: String) { report(Feedback(text: problem, isProblem: true)) }

    /// Tells how something started elsewhere ended.
    func report(_ result: Feedback) { feedback = result }

    /// Stops the voice and keeps the text.
    func hush() { speech.stop() }

    /// Reads the text; commands that write data wait in `pending`.
    func submit() async { await submit(spoken: false) }

    private func submit(spoken: Bool) async {
        let text = input.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !text.isEmpty, !isWorking else { return }
        clear()
        isSpoken = spoken
        submitted = input
        let command = core.interpret(input: text)
        if command == .unknown {
            await think(text)
        } else if command == .askAboutClipboard {
            await thinkAboutCopied(text)
        } else if commandNeedsConfirmation(command: command) {
            pending = command
            proposedAt = .now
        } else {
            pending = nil
            await run(command)
        }
    }

    /// Reads the text, or accepts the proposal. A second Return right after the first is a slip, not an answer.
    func pressReturn() async {
        if pending == nil { return await submit() }
        if proposedAt.duration(to: .now) > .milliseconds(600) { await confirm() }
    }

    /// Carries out the pending request.
    func confirm() async {
        guard let command = pending, !isWorking else { return }
        await run(command)
    }

    /// Typing again discards a proposal; clearing after success keeps its message.
    /// The field also reports text written by voice, which is not typing.
    func edited() {
        guard input != submitted else { return }
        submitted = nil
        pending = nil
        if !input.isEmpty { clear() }
    }

    /// Drops the pending request and any message. Returns false when there was nothing to drop.
    @discardableResult
    func cancel() -> Bool {
        // The first Escape only silences; the text stays to be read.
        if speech.stop() { return true }
        let hadSomething =
            pending != nil || feedback != nil || isListening || answer != nil || unanswered != nil || isThinking || !files.isEmpty
            || !choices.isEmpty || showsHelp || showsClips
        stopListening()
        if answer != nil || isThinking { brain.forget() }
        pending = nil
        clear()
        return hadSomething
    }

    private func clear() {
        speech.stop()
        choices = []
        showsClips = false
        feedback = nil
        answer = nil
        unanswered = nil
        files = []
        showsHelp = false
        if isThinking {
            thought += 1
            isThinking = false
            isWorking = false
        }
    }

    /// Asks the model, or says what is missing. A late answer to an abandoned question is dropped.
    private func thinkAboutCopied(_ question: String) async {
        guard let text = copied(), !text.isEmpty else {
            feedback = Feedback(text: String(localized: "There is no copied text."), isProblem: true)
            return
        }
        guard text.count <= Self.longestCopy else {
            feedback = Feedback(text: String(localized: "The copied text is too long."), isProblem: true)
            return
        }
        await think(question, about: text)
    }

    private func think(_ question: String, about text: String? = nil) async {
        guard brain.isReady else {
            unanswered = question
            return
        }
        thought += 1
        let current = thought
        isThinking = true
        isWorking = true
        let result: Result<Reply, any Error>
        do { result = .success(try await brain.ask(question, about: text, byVoice: isSpoken)) } catch { result = .failure(error) }
        guard current == thought else { return }
        isThinking = false
        isWorking = false
        switch result {
        case .success(.say(let text, let isWhole)):
            answer = text
            input = ""
            tell(text, isWhole: isWhole)
        case .success(.propose(let command)) where commandNeedsConfirmation(command: command):
            pending = command
            proposedAt = .now
        case .success(.propose(let command)): await run(command, isProposal: true)
        case .failure(let error): feedback = Feedback(text: BrainModel.explain(error), isProblem: true)
        }
    }

    /// Gets the user's languages ready for the first time they talk.
    func prepareVoice() async { await voice.prepare() }

    /// Turns the microphone off and drops what was heard.
    func stopListening() {
        guard isListening else { return }
        discardsSpeech = true
        voice.stop()
    }

    /// The user let go: sends what was heard, last words included.
    func release() {
        guard isHolding else { return }
        isHolding = false
        voice.finish()
    }

    /// Listens until the user pauses, or lets go when holding, then submits what was heard.
    func listen(holding: Bool = false, apart: Bool = false) async {
        guard !isListening else { return voice.finish() }
        speech.stop()
        cancel()
        isHolding = holding
        isApart = apart
        input = ""
        isListening = true
        discardsSpeech = false
        defer {
            isListening = false
            isHolding = false
            isApart = false
            levels = levels.map { _ in 0 }
        }
        var pause = Task {}
        defer { pause.cancel() }
        do {
            let events = try await SystemPrompt.during { try await voice.start() }
            // The user may have left while the microphone was getting ready.
            if discardsSpeech { voice.stop() }
            pause.cancel()
            // Let go while the microphone was getting ready.
            if holding, !isHolding { voice.finish() }
            pause = stopVoice(after: holding ? Self.longestHold : Self.patience)
            for try await event in events where !discardsSpeech {
                switch event {
                case .level(let level): levels = levels.dropFirst() + [level]
                case .text(let text):
                    input = text
                    guard !holding else { continue }
                    pause.cancel()
                    pause = stopVoice(after: Self.silence)
                }
            }
            guard !discardsSpeech else { return }
            if input.isEmpty { feedback = Feedback(text: String(localized: "I did not hear anything."), isProblem: true) }
            if !input.isEmpty { onHeard() }
            await submit(spoken: true)
        } catch VoiceError.notAllowed {
            feedback = Feedback(text: String(localized: "Allow the microphone in Settings to talk to Kaleido."), isProblem: true)
        } catch VoiceError.unavailable {
            feedback = Feedback(text: String(localized: "This Mac cannot turn speech into text. Type it instead."), isProblem: true)
        } catch VoiceError.unsupported {
            feedback = Feedback(text: String(localized: "This Mac cannot transcribe your language."), isProblem: true)
        } catch {
            guard !discardsSpeech else { return }
            feedback = Feedback(text: String(localized: "Could not listen. \(error.localizedDescription)"), isProblem: true)
        }
    }

    private func stopVoice(after delay: Duration) -> Task<Void, Never> {
        Task { [voice] in
            try? await Task.sleep(for: delay)
            if !Task.isCancelled { voice.finish() }
        }
    }

    /// Opens the app the user chose among several.
    func choose(_ app: AppChoice) async {
        clear()
        await run(.system(tool: .openApp(name: app.name, role: nil)))
    }

    /// Says an answer out loud if the question was spoken, or if the user asked to hear it whole, and the rules allow it.
    private func tell(_ text: String, isWhole: Bool = false) {
        guard isSpoken || isWhole else { return }
        let isSpoken = isSpoken
        Task { await speech.answer(text, askedByVoice: isSpoken, isWhole: isWhole) }
    }

    /// `isProposal` marks what the model already understood, so it is not asked again.
    private func run(_ command: Command, isProposal: Bool = false) async {
        isWorking = true
        defer { isWorking = false }
        do {
            let done = try await execute(command)
            feedback = done.text.isEmpty ? nil : done
            if !done.isProblem {
                if command.isWorthSaying { tell(answer ?? done.text) }
                pending = nil
                input = ""
                clearSoon()
            }
        } catch AgendaError.accessDenied(let kind) {
            let text = kind == .calendar ? String(localized: "Calendar access is missing.") : String(localized: "Reminders access is missing.")
            feedback = Feedback(text: text, isProblem: true)
        } catch AgendaError.noDestination(let kind) {
            let text =
                kind == .calendar ? String(localized: "You have no default calendar.") : String(localized: "You have no default reminders list.")
            feedback = Feedback(text: text, isProblem: true)
        } catch ToolError.notFound(let name) {
            // The name may be a way of speaking that the model understands.
            if case .system(.openApp) = command, !isProposal, brain.isReady, let question = submitted {
                isWorking = false
                return await think(question)
            }
            feedback = Feedback(text: String(localized: "I could not find “\(name)”."), isProblem: true)
        } catch ToolError.notAllowed {
            feedback = Feedback(text: String(localized: "Allow it in System Settings, Privacy & Security, Automation."), isProblem: true)
        } catch ToolError.unsupported {
            feedback = Feedback(text: String(localized: "This Mac cannot do that."), isProblem: true)
        } catch ToolError.failed {
            feedback = Feedback(text: String(localized: "macOS could not do that."), isProblem: true)
        } catch {
            feedback = Feedback(text: String(localized: "Not saved. \(error.localizedDescription)"), isProblem: true)
        }
    }

    private func clearSoon() {
        cleanup?.cancel()
        cleanup = Task {
            try? await Task.sleep(for: .seconds(4))
            if !Task.isCancelled, feedback?.isProblem == false { feedback = nil }
        }
    }

    private func execute(_ command: Command) async throws -> Feedback {
        switch command {
        case .createReminder(let title, let when, let repeats):
            try await day.add(todo: title, due: when?.at.date, hasTime: when?.hasTime ?? false, repeats: repeats)
            return Feedback(text: String(localized: "Reminder saved."))
        case .createEvent(let title, let start, let end, let repeats):
            try await day.add(meeting: title, start: start.date, end: end.date, repeats: repeats)
            return Feedback(text: String(localized: "Event added to your calendar."))
        case .startAwake(let span):
            presence.start(span)
            return Feedback(text: String(localized: "Your Mac will stay awake."))
        case .stopAwake:
            presence.stop()
            return Feedback(text: presence.summary)
        case .startTimer(let minutes):
            timer.start(minutes: minutes)
            return Feedback(text: String(localized: "Timer set for \(minutes) min."))
        case .stopTimer:
            timer.stop()
            return Feedback(text: String(localized: "Timer cancelled."))
        case .music(let action):
            let request: PlayerCommand =
                switch action {
                case .play: .play
                case .pause: .pause
                case .next: .next
                case .previous: .previous
                }
            guard await music.send(request) else { return Feedback(text: music.problem ?? "", isProblem: true) }
            return Feedback(text: String(localized: "Done."))
        case .call(let action):
            if let problem = await calls.act(action) { return Feedback(text: problem, isProblem: true) }
            return Feedback(text: String(localized: "Done."))
        case .studio(let action):
            if let problem = await studio.act(action) { return Feedback(text: problem, isProblem: true) }
            return Feedback(text: String(localized: "Done."))
        case .showLyrics:
            guard music.media != nil else { return Feedback(text: String(localized: "Nothing playing"), isProblem: true) }
            onShowLyrics()
            return Feedback(text: "")
        case .setAppVolume(let name, let change):
            if let problem = await mixer.act(on: name, change) { return Feedback(text: problem, isProblem: true) }
            return Feedback(text: String(localized: "Done."))
        case .showMixer:
            onShowMixer()
            return Feedback(text: "")
        case .showControls:
            onShowControls()
            return Feedback(text: "")
        case .setWidget(let kind, let on):
            desktop.set(kind, on: on)
            return Feedback(text: String(localized: "Done."))
        case .showDesktop:
            onShowDesktop()
            return Feedback(text: "")
        case .showChat(let on): return chat.show(on).map { Feedback(text: $0, isProblem: true) } ?? Feedback(text: "")
        case .setTheme(let theme):
            presence.settings.theme = theme
            return Feedback(text: String(localized: "Done."))
        case .showClips:
            showsClips = true
            return Feedback(text: "")
        case .count(let from, let to):
            let isCounting = speech.count(from: from, to: to, asked: submitted ?? "") { [weak self] in self?.answer = $0.formatted() }
            guard !isCounting else { return Feedback(text: "") }
            return Feedback(text: String(localized: "I stay quiet while you are in a meeting or the sound is off."), isProblem: true)
        case .showDay:
            await day.reload()
            onShowDay()
            return Feedback(text: String(localized: "Here is your day."))
        case .incomplete(.time):
            return Feedback(text: String(localized: "At what time? Add it and press Return again."), isProblem: true)
        case .incomplete(.title):
            return Feedback(text: String(localized: "What is it about? Add it and press Return again."), isProblem: true)
        case .system(.recordScreen(let on)): return await record(on)
        case .system(let tool): return try await use(tool)
        case .show(let text):
            answer = text
            return Feedback(text: "")
        case .help:
            showsHelp = true
            return Feedback(text: "")
        case .unknown, .askAboutClipboard:
            return Feedback(text: String(localized: "I did not get that. Try one of the examples."), isProblem: true)
        }
    }

    private func record(_ on: Bool) async -> Feedback {
        if on {
            guard let problem = await recording.start() else { return Feedback(text: "") }
            return Feedback(text: problem, isProblem: true)
        }
        if recording.startedAt != nil {
            await recording.stop()
            return Feedback(text: "")
        }
        // "Stop recording" is about whoever records.
        guard studio.state.isRecording else { return Feedback(text: String(localized: "Nothing is being recorded."), isProblem: true) }
        if let problem = await studio.act(.stopRecording) { return Feedback(text: problem, isProblem: true) }
        return Feedback(text: String(localized: "Done."))
    }

    private func use(_ tool: SystemTool) async throws -> Feedback {
        switch try await SystemPrompt.during({ try await tools.run(tool) }) {
        case .done:
            if case .createNote = tool { return Feedback(text: String(localized: "Note saved.")) }
            if case .muteMicrophone(let on) = tool {
                return Feedback(text: on ? String(localized: "Your microphone is off.") : String(localized: "Your microphone is on."))
            }
            return Feedback(text: String(localized: "Done."))
        case .files(let found):
            files = found
            return found.isEmpty ? Feedback(text: String(localized: "No file has that name."), isProblem: true) : Feedback(text: "")
        case .copied(let text):
            guard !text.isEmpty else { return Feedback(text: String(localized: "There is no text there."), isProblem: true) }
            guard case .readScreen = tool else { return Feedback(text: String(localized: "\(text) copied.")) }
            answer = text
            return Feedback(text: String(localized: "Copied."))
        case .cancelled: return Feedback(text: "")
        case .choices(let apps):
            choices = apps
            return Feedback(text: "")
        case .load(let processor, let graphics, let used, let total):
            let percent = FloatingPointFormatStyle<Double>.Percent().precision(.fractionLength(0)), style = ByteCountFormatStyle(style: .memory)
            let share = processor.formatted(percent)
            let text = String(localized: "Processor at \(share). Memory: \(used.formatted(style)) of \(total.formatted(style)).")
            guard let graphics else { return Feedback(text: text) }
            return Feedback(text: text + " " + String(localized: "Graphics at \(graphics.formatted(percent))."))
        case .battery(let percent, let isCharging):
            return Feedback(text: isCharging ? String(localized: "Battery at \(percent)%, charging.") : String(localized: "Battery at \(percent)%."))
        case .noBattery: return Feedback(text: String(localized: "This Mac has no battery."))
        case .storage(let free, let total):
            let style = ByteCountFormatStyle(style: .file)
            return Feedback(text: String(localized: "\(free.formatted(style)) free of \(total.formatted(style))."))
        }
    }
}

extension Command {
    /// Results the user asked to know. Saying "done" out loud adds nothing.
    fileprivate var isWorthSaying: Bool {
        switch self {
        case .show, .system(.battery), .system(.storage), .system(.load), .startTimer: true
        default: false
        }
    }
}
