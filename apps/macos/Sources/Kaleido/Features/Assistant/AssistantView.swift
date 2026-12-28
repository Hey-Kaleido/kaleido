import KaleidoCore
import KaleidoPorts
import SwiftUI

/// Text and voice requests, with a proposal to confirm.
struct AssistantView: View {
    /// Feature state.
    @Bindable var model: AssistantModel
    /// Agents that can take a question.
    let agents: AgentsModel
    /// Texts copied lately.
    let clips: ClipsModel
    /// Weather of the user's town.
    let weather: WeatherModel
    /// Expression of the mark.
    let mood: MarkMood
    /// Where the mark leans.
    let gaze: CGSize
    /// Shares the mark with the collapsed island.
    let namespace: Namespace.ID
    @FocusState private var focused: Bool
    @State private var cursor: TextSelection?
    @State private var ideas = Array(Ability.all.shuffled().prefix(3))

    var body: some View {
        ZStack {
            if model.isListening && !model.isApart || model.isThinking {
                VoiceView(model: model).transition(.blurReplace)
            } else {
                typed.transition(.blurReplace)
            }
        }
        .onDisappear { if !model.isApart { model.stopListening() } }
        .animation(Motion.expand, value: model.isListening && !model.isApart || model.isThinking)
        .animation(Motion.content, value: model.pending)
        .animation(Motion.content, value: model.feedback)
        .animation(Motion.content, value: model.answer)
        .animation(Motion.content, value: model.unanswered)
        .animation(Motion.content, value: model.files)
        .animation(Motion.content, value: model.showsHelp)
        .animation(Motion.content, value: model.showsClips)
        .animation(Motion.content, value: model.showsWeather)
        .animation(Motion.content, value: model.choices)
        .animation(Motion.content, value: model.isSpeaking)
        .animation(Motion.content, value: model.input.isEmpty)
    }

    private var typed: some View {
        VStack(alignment: .leading, spacing: 14) {
            HStack(spacing: 14) {
                KaleidoMark(mood: mood, size: 24, gaze: gaze).matchedGeometryEffect(id: "mark", in: namespace, properties: .position)
                TextField("Ask for something", text: $model.input, selection: $cursor)
                    .textFieldStyle(.plain)
                    .font(.title2)
                    .focused($focused)
                    .onSubmit { Task { await model.pressReturn() } }
                    .onChange(of: model.input) { model.edited() }
                    .onAppear {
                        model.prepareReasoning()
                        focused = true
                        // Taking focus selects everything, and the next key would erase it.
                        Task { cursor = TextSelection(insertionPoint: model.input.endIndex) }
                    }
                action
            }
            .frame(minHeight: 34)
            if let pending = model.pending {
                ConfirmCard(command: pending, model: model).transition(.blurReplace)
            } else if let answer = model.answer {
                AnswerCard(text: answer, isSpeaking: model.isSpeaking, hush: model.hush).transition(.blurReplace)
            } else if model.showsHelp {
                HelpCard(choose: write).transition(.blurReplace)
            } else if model.showsClips {
                ClipsCard(model: clips).transition(.blurReplace)
            } else if model.showsWeather {
                WeatherCard(model: weather).transition(.blurReplace)
            } else if !model.choices.isEmpty {
                ChoicesCard(apps: model.choices) { app in Task { await model.choose(app) } }.transition(.blurReplace)
            } else if !model.files.isEmpty {
                FilesCard(files: model.files).transition(.blurReplace)
            } else if let question = model.unanswered {
                UnansweredCard(question: question, agents: agents).transition(.blurReplace)
            } else if model.input.isEmpty, model.feedback == nil {
                suggestions.transition(.blurReplace)
            }
            // The card already says it.
            if let feedback = model.feedback, !model.showsWeather || feedback.isProblem {
                Label(feedback.text, systemImage: feedback.isProblem ? "questionmark.circle.fill" : "checkmark.circle.fill")
                    .font(.body)
                    .foregroundStyle(feedback.isProblem ? Palette.ember : Palette.mint)
                    .symbolEffect(.bounce, value: feedback)
                    .fixedSize(horizontal: false, vertical: true)
                    .transition(.blurReplace)
            }
        }
    }

    @ViewBuilder private var action: some View {
        if !model.input.isEmpty, model.pending == nil, !model.isWorking {
            Button {
                Task { await model.submit() }
            } label: {
                icon("arrow.up", .blue)
            }
            .buttonStyle(PressStyle())
            .accessibilityLabel("Send")
        } else {
            HoldButton {
                Task { await model.listen() }
            } hold: {
                Task { await model.listen(holding: true) }
            } release: {
                model.release()
            } label: {
                icon("mic.fill", Palette.card)
            }
            .accessibilityLabel("Dictate")
            .help("Click to dictate, or hold to talk")
        }
    }

    private func icon(_ symbol: String, _ color: Color) -> some View {
        Image(systemName: symbol).font(.body.weight(.semibold)).frame(width: 32, height: 32).background(color, in: .circle).contentShape(.circle)
    }

    private var suggestions: some View {
        Card {
            ForEach(ideas, id: \.symbol) { idea in
                Button {
                    write(idea.example)
                } label: {
                    Label {
                        Text(verbatim: idea.example).foregroundStyle(.secondary)
                    } icon: {
                        Image(systemName: idea.symbol).foregroundStyle(idea.color).frame(width: 22)
                    }
                    .font(.body).frame(maxWidth: .infinity, alignment: .leading).contentShape(.rect)
                }
                .buttonStyle(.plain)
            }
            Button {
                model.input = String(localized: "What can you do?")
                Task { await model.submit() }
            } label: {
                Text("See everything I can do").font(.body.weight(.medium)).frame(maxWidth: .infinity, alignment: .leading).contentShape(.rect)
            }
            .buttonStyle(.plain)
        }
    }

    private func write(_ example: String) {
        model.cancel()
        model.input = example
        focused = true
    }
}

private struct ConfirmCard: View {
    let command: Command
    let model: AssistantModel

    var body: some View {
        VStack(spacing: 12) {
            HStack(spacing: 12) {
                Image(systemName: look.symbol)
                    .font(.title3.weight(.semibold))
                    .foregroundStyle(.white)
                    .frame(width: 38, height: 38)
                    .background(look.color, in: .rect(cornerRadius: 10, style: .continuous))
                VStack(alignment: .leading, spacing: 2) {
                    Text(verbatim: title).font(.headline).lineLimit(2)
                    Text(verbatim: detail).font(.callout).foregroundStyle(.secondary)
                }
                Spacer(minLength: 0)
            }
            HStack(spacing: 8) {
                Button {
                    model.cancel()
                } label: {
                    Text("Cancel").frame(maxWidth: .infinity)
                }.buttonStyle(.bordered)
                Button {
                    Task { await model.confirm() }
                } label: {
                    Text(look.action).frame(maxWidth: .infinity)
                }
                .buttonStyle(.borderedProminent)
                .disabled(model.isWorking)
            }
            .buttonBorderShape(.capsule)
            .controlSize(.large)
        }
        .padding(12)
        .background(Palette.card, in: .rect(cornerRadius: Metrics.cardRadius, style: .continuous))
    }

    private var look: (symbol: String, color: Color, action: LocalizedStringKey) {
        switch command {
        case _ where !needsConfirmation(command: command): (Ability.of(command).symbol, Ability.of(command).color, "Yes")
        case .createEvent: ("calendar", .red, "Add Event")
        case .system(.createNote): ("note.text", .orange, "Save")
        case .system(.quitApp): ("xmark.app", .gray, "Quit App")
        case .browser: ("xmark.square", .gray, "Close Tab")
        case .system(.runShortcut): ("square.2.layers.3d", .indigo, "Run")
        default: ("checklist", .blue, "Save")
        }
    }

    private var title: String {
        switch command {
        case .createReminder(let title, _, _), .createEvent(let title, _, _, _), .system(.createNote(let title)), .system(.quitApp(let title, _)),
            .system(.runShortcut(let title)):
            title
        case .browser(.closeTab, _): String(localized: "Close this tab?")
        case .playMusic(let query, _): String(localized: "Play “\(query)”")
        case .system(.openApp(let name, _)): String(localized: "Open “\(name)”")
        case .system(.search(_, let query)), .browser(.search(let query), _): String(localized: "Search for “\(query)”")
        default: Ability.of(command).name
        }
    }

    private func again(_ repeats: Repeat?) -> String {
        switch repeats {
        case nil: ""
        case .daily: " · " + String(localized: "Every day")
        case .days(let days) where Array(days) == [1, 2, 3, 4, 5]: " · " + String(localized: "Monday to Friday")
        case .days(let days): " · " + days.map { Calendar.current.weekdaySymbols[Int($0) % 7] }.formatted(.list(type: .and))
        case .weekly: " · " + String(localized: "Every week")
        case .monthly: " · " + String(localized: "Every month")
        }
    }

    private var detail: String {
        let day = Date.FormatStyle.dateTime.weekday(.wide).day().month(.wide)
        switch command {
        case .createReminder(_, let when?, let repeats):
            return when.at.date.formatted(when.hasTime ? day.hour().minute() : day).capitalizedFirst + again(repeats)
        case .createReminder: return String(localized: "No date")
        case .createEvent(_, let start, let end, let repeats):
            return start.date.formatted(day).capitalizedFirst + ", " + (start.date..<end.date).formatted(date: .omitted, time: .shortened)
                + again(repeats)
        case .system(.createNote): return String(localized: "New note in Notes")
        case .system(.quitApp): return String(localized: "The app may ask you to save first")
        case .browser(.closeTab, _): return String(localized: "What you wrote in it may be lost")
        case .system(.runShortcut): return String(localized: "Runs what you made in Shortcuts")
        default: return String(localized: "Is this what you want?")
        }
    }
}
