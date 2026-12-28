import Foundation
import KaleidoCore
import KaleidoPorts
import Observation

/// The current request as the core sees it, and what only macOS can do about it.
@Observable
final class AssistantModel {
    /// Text being typed or dictated.
    var input = ""
    private var view: AssistantState
    /// True while the microphone is on.
    private(set) var isListening = false
    /// True while the user keeps a key or the button down to talk.
    private(set) var isHolding = false
    /// True while the user talks in the floating window instead of the island.
    private(set) var isApart = false
    /// Recent loudness, oldest first, from 0 to 1.
    private(set) var levels = [Float](repeating: 0, count: 24)
    /// Called when the user asks to see a part of the app.
    @ObservationIgnored var onShow: (Command) -> Void = { _ in }
    /// Called with the words once the user has finished talking.
    @ObservationIgnored var onHeard: () -> Void = {}

    @ObservationIgnored private let core: KaleidoCore
    @ObservationIgnored private let presence: PresenceModel
    @ObservationIgnored private let day: DayModel
    @ObservationIgnored private let music: MusicModel
    @ObservationIgnored private let library: LibraryModel
    @ObservationIgnored private let timer: TimerModel
    @ObservationIgnored private let brain: BrainModel
    @ObservationIgnored private let tools: any SystemTools
    @ObservationIgnored private let browser: any WebBrowser
    @ObservationIgnored private let reasoner: any Reasoner
    @ObservationIgnored private let copied: () -> String?
    @ObservationIgnored private let voice: any VoiceInput
    @ObservationIgnored private let speech: SpeechModel
    @ObservationIgnored private let calls: CallModel
    @ObservationIgnored private let recording: RecordingModel
    @ObservationIgnored private let studio: StudioModel
    @ObservationIgnored private let mixer: MixerModel
    @ObservationIgnored private let chat: ChatModel
    @ObservationIgnored private let weather: WeatherModel
    @ObservationIgnored private var discardsSpeech = false

    /// Connects the features the assistant can act on.
    init(
        core: KaleidoCore, presence: PresenceModel, day: DayModel, music: MusicModel, library: LibraryModel, timer: TimerModel, brain: BrainModel,
        tools: any SystemTools, browser: any WebBrowser, reasoner: any Reasoner,
        copied: @escaping () -> String?, voice: any VoiceInput, speech: SpeechModel, calls: CallModel, recording: RecordingModel, studio: StudioModel,
        mixer: MixerModel, chat: ChatModel, weather: WeatherModel
    ) {
        self.core = core
        view = core.assistant()
        self.presence = presence
        self.day = day
        self.music = music
        self.library = library
        self.timer = timer
        self.brain = brain
        self.tools = tools
        self.browser = browser
        self.reasoner = reasoner
        self.copied = copied
        self.voice = voice
        self.speech = speech
        self.calls = calls
        self.recording = recording
        self.studio = studio
        self.mixer = mixer
        self.chat = chat
        self.weather = weather
    }

    /// Request waiting for a yes.
    var pending: Command? { view.pending }
    /// Result of the last request, in words.
    var feedback: Feedback? { view.feedback.map { Feedback(text: words(for: $0), isProblem: isProblem(outcome: $0)) } }
    /// What the model answered, in Markdown.
    var answer: String? { view.answer }
    /// Files found by the last search.
    var files: [URL] { view.files.map { URL(filePath: $0) } }
    /// Apps that fit a name; the user chooses one.
    var choices: [AppChoice] { view.choices.map { AppChoice(name: $0.name, url: URL(filePath: $0.path)) } }
    /// True while the texts copied lately are on screen.
    var showsClips: Bool { view.showsClips }
    /// Whether to show the weather.
    var showsWeather: Bool { view.showsWeather }
    /// True while the list of abilities is on screen.
    var showsHelp: Bool { view.showsHelp }
    /// A request that no command covers and no model can answer yet.
    var unanswered: String? { view.unanswered }
    /// True while a request is being carried out.
    var isWorking: Bool { view.isWorking }
    /// True while the model writes its answer.
    var isThinking: Bool { view.isThinking }
    /// True when the result does not fit in the closed island.
    var needsRoom: Bool { assistantNeedsRoom(view: view) }
    /// True while an answer is being said out loud.
    var isSpeaking: Bool { speech.isSpeaking }

    /// Tells the user about something that went wrong later.
    func report(problem: String) { report(.problem(text: problem)) }

    /// Tells how something started elsewhere ended.
    func report(_ outcome: Outcome) { step(.reported(outcome: outcome)) }

    /// Stops the voice and keeps the text.
    func hush() { speech.stop() }

    /// Lets old results go. Call about once per second.
    func tick() { if view.feedback != nil { step(.ticked) } }

    /// Reads the text; commands that write data wait in `pending`.
    func submit() async { await handle(.submitted(text: input, byVoice: false, mind: brain.mind)) }

    /// Sends a text the user chose instead of writing it.
    func send(_ text: String) async {
        input = text
        await submit()
    }

    /// Reads the text, or accepts the proposal.
    func pressReturn() async { await handle(.returned(text: input, mind: brain.mind)) }

    /// Carries out the pending request.
    func confirm() async { await handle(.confirmed) }

    /// Tells that the field changed, by hand or by voice.
    func edited() { step(.edited(text: input)) }

    /// Opens the app the user chose among several.
    func choose(_ app: AppChoice) async { await handle(.chose(name: app.name)) }

    /// Drops the pending request and any message. Returns false when there was nothing to drop.
    @discardableResult
    func cancel() -> Bool {
        // The first Escape only silences; the text stays to be read.
        if speech.stop() { return true }
        let hadSomething = isListening || !assistantIsEmpty(view: view)
        stopListening()
        step(.cancelled)
        return hadSomething
    }

    /// Gets the user's languages ready for the first time they talk.
    func prepareVoice() async { await voice.prepare() }

    /// Loads the model that thinks, so the first request does not wait for it.
    func prepareReasoning() { reasoner.prepare() }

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
        prepareReasoning()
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
            pause = stopVoice(holding: holding, hasHeard: false)
            for try await event in events where !discardsSpeech {
                switch event {
                case .level(let level): levels = levels.dropFirst() + [level]
                case .text(let text):
                    input = text
                    guard !holding else { continue }
                    pause.cancel()
                    pause = stopVoice(holding: false, hasHeard: true)
                }
            }
            guard !discardsSpeech else { return }
            guard !input.isEmpty else { return report(.nothingHeard) }
            onHeard()
            await handle(.submitted(text: input, byVoice: true, mind: brain.mind))
        } catch VoiceError.notAllowed {
            report(problem: String(localized: "Allow the microphone in Settings to talk to Kaleido."))
        } catch VoiceError.unavailable {
            report(problem: String(localized: "This Mac cannot turn speech into text. Type it instead."))
        } catch VoiceError.unsupported {
            report(problem: String(localized: "This Mac cannot transcribe your language."))
        } catch {
            guard !discardsSpeech else { return }
            report(problem: String(localized: "Could not listen. \(error.localizedDescription)"))
        }
    }

    private func stopVoice(holding: Bool, hasHeard: Bool) -> Task<Void, Never> {
        Task { [voice] in
            try? await Task.sleep(for: .seconds(listeningSeconds(isHolding: holding, hasHeard: hasHeard)))
            if !Task.isCancelled { voice.finish() }
        }
    }

    /// Tells the core what happened and does what it asks for.
    private func handle(_ event: AssistantEvent) async {
        for effect in take(event) { await carryOut(effect) }
    }

    #if DEBUG
        /// Shows an answer that no model wrote, to look at how it is drawn.
        func pretend(answer: String) { step(.counted(text: answer)) }
    #endif

    /// For events that only need something done at once.
    private func step(_ event: AssistantEvent) { for effect in take(event) { carryOutNow(effect) } }

    private func take(_ event: AssistantEvent) -> [AssistantEffect] {
        let effects = core.assist(event: event), next = core.assistant()
        if next != view { view = next }
        return effects
    }

    @discardableResult
    private func carryOutNow(_ effect: AssistantEffect) -> Bool {
        switch effect {
        case .hush: speech.stop()
        case .clearInput: input = ""
        case .refresh:
            presence.refresh()
            timer.refresh()
        case .say(let text, let byVoice, let isWhole): Task { await speech.answer(text, askedByVoice: byVoice, isWhole: isWhole) }
        case .sayFeedback: if let text = feedback?.text { Task { await speech.answer(text, askedByVoice: true) } }
        case .readCopied, .reason, .ask, .perform: return false
        }
        return true
    }

    private func carryOut(_ effect: AssistantEffect) async {
        if carryOutNow(effect) { return }
        switch effect {
        case .readCopied(let question): await handle(.copiedRead(question: question, text: copied()))
        case .reason(let attempt, let request):
            await handle(.reasoned(attempt: attempt, verdict: await core.reason(request: request, model: reasoner)))
        case .ask(let attempt, let question):
            do {
                await handle(.answered(attempt: attempt, reply: try await brain.ask(question)))
            } catch { await handle(.answerFailed(attempt: attempt, reason: BrainModel.explain(error))) }
        case .perform(let command, let request): await handle(.performed(outcome: await perform(command, asked: request)))
        default: break
        }
    }

    private func perform(_ command: Command, asked request: String) async -> Outcome {
        do { return try await execute(command, asked: request) } catch AgendaError.accessDenied(let kind) {
            return .problem(
                text: kind == .calendar ? String(localized: "Calendar access is missing.") : String(localized: "Reminders access is missing."))
        } catch AgendaError.noDestination(let kind) {
            return .problem(
                text: kind == .calendar
                    ? String(localized: "You have no default calendar.") : String(localized: "You have no default reminders list."))
        } catch ToolError.notFound(let name) {
            return .notFound(name: name)
        } catch ToolError.notAllowed {
            return .problem(text: String(localized: "Allow it in System Settings, Privacy & Security, Automation."))
        } catch ToolError.unsupported {
            return .problem(text: String(localized: "This Mac cannot do that."))
        } catch ToolError.refused(let app) {
            return .problem(text: String(localized: "\(app) does not let other apps do that."))
        } catch ToolError.noBrowser {
            return .problem(text: String(localized: "Open a browser first."))
        } catch ToolError.failed {
            return .problem(text: String(localized: "macOS could not do that."))
        } catch {
            return .problem(text: String(localized: "Not saved. \(error.localizedDescription)"))
        }
    }

    private func execute(_ command: Command, asked request: String) async throws -> Outcome {
        switch command {
        case .createReminder(let title, let when, let repeats):
            try await day.add(todo: title, due: when?.at.date, hasTime: when?.hasTime ?? false, repeats: repeats)
            return .reminderSaved
        case .createEvent(let title, let start, let end, let repeats):
            try await day.add(meeting: title, start: start.date, end: end.date, repeats: repeats)
            return .eventAdded
        case .music(let action, let service):
            return await music.send(PlayerCommand(action), on: service) ? .done : .problem(text: music.problem ?? "")
        case .nameSong:
            guard let song = music.media?.reading, !song.title.isEmpty else { return .problem(text: String(localized: "Nothing playing")) }
            return .told(text: [song.title, song.artist].filter { !$0.isEmpty }.joined(separator: " · "))
        case .browser(let action, let name):
            if case .copied(let address) = try await SystemPrompt.during({ try await browser.run(action, in: name) }) {
                return .copied(text: address, isAnswer: true)
            }
            return .done
        case .playMusic(let query, let service):
            switch await library.play(named: query, on: service) {
            case .playing: return .done
            case .searching(let app):
                step(.counted(text: String(localized: "I searched for “\(query)” in \(app). Choose what to play there.")))
                return .quiet
            case .failed(let problem): return .problem(text: problem)
            }
        case .call(let action): return Self.ended(await calls.act(action))
        case .studio(let action): return Self.ended(await studio.act(action))
        case .setAppVolume(let name, let change): return Self.ended(await mixer.act(on: name, change))
        case .showChat(let on): return chat.show(on).map { .problem(text: $0) } ?? .quiet
        case .setWidget(let kind, let on):
            // Only the user can place a widget: macOS gives apps no way to do it.
            let name = String(localized: kind.title)
            step(
                .counted(
                    text: on
                        ? String(localized: "Right-click the desktop, choose Edit Widgets, look for Kaleido and drag “\(name)” where you want it.")
                        : String(localized: "Right-click “\(name)” on the desktop and choose Remove Widget.")))
            return .quiet
        case .count(let from, let to) where lastCounted(from: from, to: to) != to:
            let text = Self.taste(from: from, to: to)
            step(.counted(text: text))
            Task { await speech.answer(text, askedByVoice: true, isWhole: true) }
            return .quiet
        case .count(let from, let to):
            let isCounting = speech.count(from: from, to: to, asked: request) { [weak self] in self?.step(.counted(text: $0.formatted())) }
            return isCounting ? .quiet : .keepsQuiet
        case .showLyrics where music.media == nil: return .problem(text: String(localized: "Nothing playing"))
        case .showDay:
            await day.reload()
            onShow(command)
            return .dayShown
        case .showWeather:
            guard weather.town != nil else {
                onShow(command)
                return .problem(text: String(localized: "Tell me your town first, in Settings."))
            }
            guard let text = await weather.tell() else {
                return .problem(text: String(localized: "The weather did not arrive. Try again in a while."))
            }
            return .told(text: text)
        case .system(.recordScreen(let on)): return await record(on)
        case .system(let tool): return try await use(tool)
        default:
            onShow(command)
            return .quiet
        }
    }

    /// Says how long the whole count would take, at one number per second, and starts it.
    private static func taste(from: UInt32, to: UInt32) -> String {
        let last = lastCounted(from: from, to: to), distance = Int64(from < to ? to - from : from - to)
        let numbers = stride(from: Int64(from), through: Int64(last), by: from < to ? 1 : -1).map { $0.formatted() }.joined(separator: ", ")
        let time = Duration.seconds(distance).formatted(.units(allowed: [.days, .hours, .minutes], width: .wide, maximumUnitCount: 1))
        return String(localized: "Counting to \(to.formatted()) would take me about \(time). It starts like this: \(numbers)… and so on.")
    }

    private static func ended(_ problem: String?) -> Outcome { problem.map { .problem(text: $0) } ?? .done }

    private func record(_ on: Bool) async -> Outcome {
        if on {
            guard let problem = await recording.start() else { return .quiet }
            return .problem(text: problem)
        }
        if recording.startedAt != nil {
            await recording.stop()
            return .quiet
        }
        // "Stop recording" is about whoever records.
        guard studio.state.isRecording else { return .problem(text: String(localized: "Nothing is being recorded.")) }
        if let problem = await studio.act(.stopRecording) { return .problem(text: problem) }
        return .done
    }

    private func use(_ tool: SystemTool) async throws -> Outcome {
        switch try await SystemPrompt.during({ try await tools.run(tool) }) {
        case .done:
            if case .createNote = tool { return .noteSaved }
            if case .muteMicrophone(let on) = tool { return .microphone(isOn: !on) }
            return .done
        case .files(let found): return .files(paths: found.map(\.path))
        case .copied(let text):
            if case .readScreen = tool { return text.isEmpty ? .noText : .copied(text: text, isAnswer: true) }
            return text.isEmpty ? .noText : .copied(text: text, isAnswer: false)
        case .cancelled: return .quiet
        case .choices(let apps): return .choices(apps: apps.map { AppOption(name: $0.name, path: $0.url.path) })
        case .load(let processor, let graphics, let used, let total):
            let percent = FloatingPointFormatStyle<Double>.Percent().precision(.fractionLength(0)), style = ByteCountFormatStyle(style: .memory)
            let share = processor.formatted(percent)
            let text = String(localized: "Processor at \(share). Memory: \(used.formatted(style)) of \(total.formatted(style)).")
            guard let graphics else { return .told(text: text) }
            return .told(text: text + " " + String(localized: "Graphics at \(graphics.formatted(percent))."))
        case .battery(let percent, let isCharging):
            return .told(text: isCharging ? String(localized: "Battery at \(percent)%, charging.") : String(localized: "Battery at \(percent)%."))
        case .noBattery: return .told(text: String(localized: "This Mac has no battery."))
        case .storage(let free, let total):
            let style = ByteCountFormatStyle(style: .file)
            return .told(text: String(localized: "\(free.formatted(style)) free of \(total.formatted(style))."))
        }
    }

    private func words(for outcome: Outcome) -> String {
        switch outcome {
        case .quiet, .files, .choices: ""
        case .done: String(localized: "Done.")
        case .reminderSaved: String(localized: "Reminder saved.")
        case .eventAdded: String(localized: "Event added to your calendar.")
        case .noteSaved: String(localized: "Note saved.")
        case .staysAwake: String(localized: "Your Mac will stay awake.")
        case .awakeEnded: presence.summary
        case .timerSet(let minutes): String(localized: "Timer set for \(minutes) min.")
        case .timerCancelled: String(localized: "Timer cancelled.")
        case .dayShown: String(localized: "Here is your day.")
        case .microphone(let isOn): isOn ? String(localized: "Your microphone is on.") : String(localized: "Your microphone is off.")
        case .copied(let text, let isAnswer): isAnswer ? String(localized: "Copied.") : String(localized: "\(text) copied.")
        case .told(let text), .problem(let text): text
        case .notFound(let name): String(localized: "I could not find “\(name)”.")
        case .noFiles: String(localized: "No file has that name.")
        case .noText: String(localized: "There is no text there.")
        case .nothingCopied: String(localized: "There is no copied text.")
        case .copiedTooLong: String(localized: "The copied text is too long.")
        case .nothingHeard: String(localized: "I did not hear anything.")
        case .keepsQuiet: String(localized: "I stay quiet while you are in a meeting or the sound is off.")
        case .needsTime: String(localized: "At what time? Add it and press Return again.")
        case .needsTitle: String(localized: "What is it about? Add it and press Return again.")
        }
    }
}

/// Result of a request, shown under the text field.
struct Feedback: Equatable {
    /// Sentence for the user.
    let text: String
    /// True when something is missing or failed.
    let isProblem: Bool
}

extension PlayerCommand {
    /// The one that does what the user said.
    fileprivate init(_ action: MusicAction) {
        self =
            switch action {
            case .play: .play
            case .pause: .pause
            case .next: .next
            case .previous: .previous
            case .shuffle: .shuffle(true)
            case .inOrder: .shuffle(false)
            case .repeat: .repeats(true)
            case .playOnce: .repeats(false)
            case .favorite: .favorite
            }
    }
}
