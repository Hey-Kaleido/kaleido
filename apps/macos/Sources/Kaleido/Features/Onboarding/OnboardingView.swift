import KaleidoCore
import KaleidoPorts
import SwiftUI

/// Steps of the welcome window, in order.
enum OnboardingPage: Int, CaseIterable {
    /// Greeting.
    case hello
    /// Name and pieces.
    case you
    /// Calendar and reminders.
    case day
    /// Awake and chat presence.
    case presence
    /// Coding agents.
    case agents
    /// First request.
    case ready

    /// Where the user left off.
    static var saved: OnboardingPage {
        get { OnboardingPage(rawValue: UserDefaults.standard.integer(forKey: "onboarding.page")) ?? .hello }
        set { UserDefaults.standard.set(newValue.rawValue, forKey: "onboarding.page") }
    }
}

/// Greets the user and sets up each feature, all of it optional.
struct OnboardingView: View {
    /// Whole app state.
    let model: AppModel
    /// Page on screen.
    @State var page = OnboardingPage.hello
    /// Called after the last page.
    let finish: () -> Void
    @State private var forward = true
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    /// Creates the window's content, starting at `page`.
    init(model: AppModel, page: OnboardingPage = .hello, finish: @escaping () -> Void) {
        self.model = model
        self.finish = finish
        _page = State(initialValue: page)
    }

    var body: some View {
        ZStack {
            Color.black
            Aurora().opacity(page == .hello ? 1 : page == .ready ? 0.7 : 0).animation(.smooth(duration: 1), value: page)
            VStack(spacing: 0) {
                content
                    .id(page)
                    .transition(PageTransition(forward: forward))
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                footer
            }
            .padding(.horizontal, 56)
            .padding(.top, 48)
            .padding(.bottom, 32)
        }
        .animation(Motion.pick(.smooth(duration: 0.5), reduce: reduceMotion), value: page)
        .onChange(of: page) { OnboardingPage.saved = page }
        .foregroundStyle(.white)
        .frame(width: 640, height: 560)
        .ignoresSafeArea()
        .environment(\.colorScheme, .dark)
    }

    @ViewBuilder private var content: some View {
        switch page {
        case .hello: HelloPage()
        case .you: YouPage(model: model.presence)
        case .day:
            StepPage(
                symbol: "calendar", color: Palette.ember, title: "Your day, in sight",
                text: "Kaleido tells you when a meeting is about to start and saves what you ask it to remember."
            ) {
                Card {
                    if model.day.calendarAccess == .granted {
                        granted("Calendar")
                    } else {
                        AccessRow(symbol: "calendar", title: "Calendar", reason: "See and add events.", denied: model.day.calendarAccess == .denied) {
                            Task { await model.day.allow(.calendar) }
                        }
                    }
                    if model.day.reminderAccess == .granted {
                        granted("Reminders")
                    } else {
                        AccessRow(
                            symbol: "checklist", title: "Reminders", reason: "See, add and complete reminders.",
                            denied: model.day.reminderAccess == .denied
                        ) {
                            Task { await model.day.allow(.reminders) }
                        }
                    }
                }
            }
        case .presence:
            StepPage(
                symbol: "sun.max.fill", color: Palette.sky, title: "Awake when you need it",
                text: "Keep your Mac from sleeping, and Teams and Slack from marking you away while you read or think."
            ) {
                Card {
                    Toggle(isOn: Binding(get: { model.presence.settings.presenceEnabled }, set: model.presence.setPresence)) {
                        VStack(alignment: .leading, spacing: 2) {
                            Text("Stay active in Teams and Slack").font(.body.weight(.medium))
                            Text("Needs Accessibility access to move the pointer one pixel. Check that your company allows it.").font(.callout)
                                .foregroundStyle(.secondary)
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                    }
                    .toggleStyle(.switch)
                    .tint(Palette.mint)
                }
            }
        case .agents:
            StepPage(
                symbol: "terminal.fill", color: Palette.mint, title: "Your agents, under control",
                text: "See what your coding agents are doing and answer their requests from here. Nothing is approved without your click."
            ) {
                Card {
                    ForEach(model.agents.available, id: \.self) { ConnectionRow(model: model.agents, kind: $0) }
                    if model.agents.available.isEmpty {
                        Text("No compatible agents are installed on this Mac.").font(.callout).foregroundStyle(.secondary)
                    }
                }
                if let problem = model.agents.problem { Text(problem).font(.callout).foregroundStyle(Palette.ember) }
            }
        case .ready: ReadyPage()
        }
    }

    private func granted(_ title: LocalizedStringKey) -> some View {
        HStack {
            Text(title).font(.body.weight(.medium))
            Spacer()
            Image(systemName: "checkmark.circle.fill").font(.title3).foregroundStyle(Palette.mint).accessibilityLabel("Allowed")
        }
        .transition(.blurReplace)
    }

    private var footer: some View {
        HStack {
            Button("Back") { move(-1) }
                .buttonStyle(.plain)
                .foregroundStyle(.secondary)
                .opacity(page == .hello ? 0 : 1)
                .disabled(page == .hello)
                .frame(width: 90, alignment: .leading)
            Spacer()
            HStack(spacing: 7) {
                ForEach(pages, id: \.self) { step in
                    Capsule().fill(.white.opacity(step == page ? 1 : 0.25)).frame(width: step == page ? 18 : 6, height: 6)
                }
            }
            .animation(Motion.bubble, value: page)
            .accessibilityHidden(true)
            Spacer()
            Button(page == .ready ? "Start" : "Continue") { page == .ready ? finish() : move(1) }
                .buttonStyle(.borderedProminent)
                .buttonBorderShape(.capsule)
                .controlSize(.extraLarge)
                .keyboardShortcut(.defaultAction)
                .frame(minWidth: 90, alignment: .trailing)
        }
    }

    /// Pages about pieces the user did not choose are skipped.
    private var pages: [OnboardingPage] {
        let kept = model.presence.settings.modules
        return OnboardingPage.allCases.filter { step in
            switch step {
            case .hello, .you, .ready: true
            case .day: kept.contains(.today)
            case .presence: kept.contains(.presence)
            case .agents: kept.contains(.agents)
            }
        }
    }

    private func move(_ step: Int) {
        guard let index = pages.firstIndex(of: page), pages.indices.contains(index + step) else { return }
        let next = pages[index + step]
        forward = step > 0
        // The outgoing page must know the direction before it leaves.
        Task { page = next }
    }
}

/// Writes the greeting by hand, then the mark unfolds.
private struct HelloPage: View {
    @State private var isWriting = false
    @State private var written: CGFloat = 0
    @State private var awake = false
    @State private var explained = false
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        VStack(spacing: 30) {
            greeting
            KaleidoMark(mood: awake ? .awake : .asleep, size: 34)
                .shadow(color: Palette.ember.opacity(awake ? 0.5 : 0), radius: 24)
                .opacity(explained ? 1 : 0)
            Text("I'm Kaleido. All your little tools, in one piece, at the top of your screen.")
                .font(.title3)
                .foregroundStyle(.secondary)
                .multilineTextAlignment(.center)
                .frame(maxWidth: 380)
                .opacity(explained ? 1 : 0)
                .offset(y: explained ? 0 : 8)
        }
        .task { await perform() }
    }

    @ViewBuilder private var greeting: some View {
        let word = String(localized: "Hello")
        if let writing = Handwriting(word) {
            writing
                .trim(from: 0, to: written)
                .stroke(.white, style: StrokeStyle(lineWidth: word.count > 5 ? 9 : 12, lineCap: .round, lineJoin: .round))
                // A round cap would leave a dot before the pen moves.
                .opacity(isWriting ? 1 : 0)
                .frame(width: 400, height: 172)
                .accessibilityElement()
                .accessibilityLabel(Text(verbatim: word))
        } else {
            Text(verbatim: word).font(.system(size: 76, weight: .bold)).opacity(written)
        }
    }

    private func perform() async {
        guard !reduceMotion else {
            (isWriting, written, awake, explained) = (true, 1, true, true)
            return
        }
        try? await Task.sleep(for: .seconds(0.8))
        isWriting = true
        withAnimation(.timingCurve(0.45, 0.05, 0.35, 1, duration: 3)) { written = 1 }
        try? await Task.sleep(for: .seconds(3))
        withAnimation(.smooth(duration: 0.9)) { explained = true }
        try? await Task.sleep(for: .seconds(0.7))
        withAnimation(.spring(response: 0.6, dampingFraction: 0.55)) { awake = true }
    }
}

/// Asks for a name and lets the user pick pieces. Everything stays on this Mac.
private struct YouPage: View {
    @Bindable var model: PresenceModel

    var body: some View {
        VStack(spacing: 14) {
            Text("Make it yours").font(.largeTitle.bold())
            Text("Choose the pieces you want close. You can change them later.").font(.title3).foregroundStyle(.secondary)
            VStack(spacing: 10) {
                Card {
                    TextField("What should I call you?", text: $model.settings.name).textFieldStyle(.plain).font(.title3)
                }
                Card { ModulePicker(selection: $model.settings.modules).toggleStyle(WideToggle()) }
            }
            .padding(.top, 8)
            Text("Your name and choices never leave this Mac.").font(.callout).foregroundStyle(.secondary)
        }
        .onAppear {
            if model.settings.name.isEmpty { model.settings.name = NSFullUserName().split(separator: " ").first.map(String.init) ?? "" }
        }
    }
}

/// A system switch pushed to the end of the row.
private struct WideToggle: ToggleStyle {
    func makeBody(configuration: Configuration) -> some View {
        HStack {
            configuration.label.font(.body.weight(.medium))
            Spacer()
            Toggle("", isOn: configuration.$isOn).toggleStyle(.switch).labelsHidden().tint(Palette.mint)
        }
    }
}

private struct StepPage<Content: View>: View {
    let symbol: String
    let color: Color
    let title: LocalizedStringKey
    let text: LocalizedStringKey
    @ViewBuilder let content: Content
    @State private var shown = false

    var body: some View {
        VStack(spacing: 16) {
            Image(systemName: symbol)
                .font(.system(size: 34, weight: .semibold))
                .frame(width: 76, height: 76)
                .background(color.gradient, in: .rect(cornerRadius: 19, style: .continuous))
                .symbolEffect(.bounce, value: shown)
            Text(title).font(.largeTitle.bold()).multilineTextAlignment(.center)
            Text(text).font(.title3).foregroundStyle(.secondary).multilineTextAlignment(.center).fixedSize(horizontal: false, vertical: true)
            VStack(spacing: 10) { content }.padding(.top, 8)
        }
        .onAppear { shown = true }
    }
}

private struct ReadyPage: View {
    private let keys = ["⌃", "⌥", "⌘", "K"]

    var body: some View {
        VStack(spacing: 22) {
            KaleidoMark(mood: .happy, size: 60)
            Text("All set").font(.largeTitle.bold())
            Text("Click the K at the top of the screen, or press").font(.title3).foregroundStyle(.secondary)
            HStack(spacing: 8) {
                ForEach(keys, id: \.self) { key in
                    Text(verbatim: key).font(.title2.weight(.semibold)).frame(width: 48, height: 48).background(
                        Palette.card, in: .rect(cornerRadius: 11, style: .continuous))
                }
            }
            .accessibilityElement()
            .accessibilityLabel("Control Option Command K")
            Text("“Remind me tomorrow at 9 to pay the bill”").font(.title3.italic())
        }
    }
}

/// Slow light rising from the bottom edge.
private struct Aurora: View {
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        TimelineView(.animation(minimumInterval: 1 / 30, paused: reduceMotion)) { context in
            let time = Float(context.date.timeIntervalSinceReferenceDate.truncatingRemainder(dividingBy: 3600))
            let sway = sin(time * 0.5) * 0.12, lift = cos(time * 0.38) * 0.07
            MeshGradient(
                width: 3, height: 3,
                points: [
                    [0, 0], [0.5, 0], [1, 0], [0, 0.62 + lift], [0.5 + sway, 0.68 - lift], [1, 0.6 - lift], [0, 1], [0.5 - sway, 1], [1, 1],
                ],
                colors: [.black, .black, .black, .black, .black, .black, Palette.sky.opacity(0.75), Palette.ember, Palette.sun.opacity(0.8)])
        }
        .accessibilityHidden(true)
    }
}
