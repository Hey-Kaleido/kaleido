import KaleidoCore
import KaleidoPorts
import SwiftUI

/// The island: a black surface that grows out of the screen edge, and its glass navigation.
struct IslandView: View {
    /// Whole app state.
    let model: AppModel
    /// Opens the island.
    let expand: () -> Void
    /// Handles the Escape key.
    let escape: () -> Void
    @Namespace private var namespace
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.openSettings) private var openSettings
    @AppStorage(SettingsPage.key) private var settingsPage = SettingsPage.general

    private var island: IslandModel { model.island }
    private var talksHere: Bool { model.assistant.isListening && !model.assistant.isApart }
    private var isPeeking: Bool { island.isHovering && !island.isExpanded }

    var body: some View {
        VStack(spacing: 10) {
            surface
                .keyframeAnimator(initialValue: 0.0, trigger: island.catches) { view, gulp in
                    view.scaleEffect(x: 1 + 0.09 * gulp, y: 1 + 0.55 * gulp, anchor: .top)
                } keyframes: { _ in
                    CubicKeyframe(reduceMotion ? 0 : 1, duration: 0.11)
                    SpringKeyframe(0, duration: 0.55, spring: .init(response: 0.32, dampingRatio: 0.45))
                }
            if island.isExpanded, !talksHere {
                NavigationBar(island: island, tabs: model.tabs, agentsWait: !model.agents.asks.isEmpty)
                    .transition(.offset(y: -30).combined(with: .scale(scale: 0.8, anchor: .top)).combined(with: .opacity))
            }
        }
        .animation(Motion.pick(island.isExpanded ? Motion.expand : Motion.collapse, reduce: reduceMotion), value: island.isExpanded)
        .animation(Motion.pick(Motion.expand, reduce: reduceMotion), value: talksHere)
        .animation(Motion.pick(Motion.expand, reduce: reduceMotion), value: island.tab)
        .animation(Motion.pick(Motion.peek, reduce: reduceMotion), value: isPeeking)
        .animation(Motion.pick(Motion.expand, reduce: reduceMotion), value: model.focus)
        .animation(Motion.pick(Motion.expand, reduce: reduceMotion), value: model.notices.flash)
        .offset(y: island.isPresent ? 0 : -island.barHeight - 12)
        .animation(Motion.pick(.spring(response: 0.7, dampingFraction: 0.68), reduce: reduceMotion), value: island.isPresent)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .environment(\.colorScheme, .dark)
        .tick(on: island.isExpanded)
        .onExitCommand(perform: escape)
        .onChange(of: island.requestedSettings) { _, page in
            guard let page else { return }
            settingsPage = page
            island.requestedSettings = nil
            NSApp.activate()
            openSettings()
        }
    }

    private var surface: some View {
        let shape = IslandShape(shoulder: Metrics.shoulder, radius: island.isExpanded ? Metrics.expandedRadius : Metrics.collapsedRadius)
        return ZStack(alignment: .top) {
            if island.isExpanded {
                ExpandedIsland(model: model, namespace: namespace)
                    .frame(width: Metrics.expandedWidth)
                    .transition(.blurReplace)
            } else {
                Button(action: expand) {
                    CollapsedIsland(model: model, namespace: namespace)
                        .frame(height: island.barHeight + (isPeeking ? 5 : 0))
                        .padding(.horizontal, isPeeking ? 6 : 0)
                        .contentShape(.rect)
                }
                .buttonStyle(.plain)
                .accessibilityLabel("Open Kaleido")
                .transition(.blurReplace)
            }
        }
        .padding(.horizontal, Metrics.shoulder)
        .background { ThemeFill(shape: shape, theme: model.presence.settings.theme, isOpen: island.isExpanded) }
        .clipShape(shape)
        .background {
            if talksHere && island.isExpanded || model.assistant.isThinking {
                Glow(shape: shape, level: talksHere ? Double(model.assistant.levels.last ?? 0) : 0.35).transition(.opacity)
            }
        }
        .animation(Motion.content, value: talksHere || model.assistant.isThinking)
        .animation(Motion.pick(Motion.expand, reduce: reduceMotion), value: model.assistant.feedback)
        .shadow(color: .black.opacity(island.isExpanded ? 0.4 : 0), radius: 22, y: 8)
        .onHover { island.isHovering = $0 }
        .dropDestination(for: URL.self) { urls, _ in
            model.shelf.add(urls)
        } isTargeted: {
            model.shelf.isTargeted = $0
        }
    }
}

/// Liquid Glass belongs to navigation, so it floats below the black content.
private struct NavigationBar: View {
    let island: IslandModel
    let tabs: [IslandTab]
    let agentsWait: Bool
    @Environment(\.openSettings) private var openSettings

    var body: some View {
        GlassEffectContainer(spacing: 8) {
            HStack(spacing: 8) {
                GlassSegments(values: tabs, selection: island.tab, height: 42, select: island.show) { tab in
                    VStack(spacing: 2) {
                        Image(systemName: tab.symbol).font(.system(size: 15, weight: .medium)).symbolEffect(.bounce, value: island.tab == tab)
                        Text(tab.title).font(.system(size: 10, weight: .medium))
                    }
                }
                .frame(width: max(84, 83 * CGFloat(tabs.count)))
                // Outside the glass, which would drain its color. Agents is the last tab.
                .overlay(alignment: .topTrailing) {
                    if agentsWait { Circle().fill(Palette.ember).frame(width: 8, height: 8).offset(x: -29, y: 6).transition(.scale) }
                }
                Button {
                    NSApp.activate()
                    openSettings()
                } label: {
                    Image(systemName: "gearshape.fill").foregroundStyle(.white).frame(width: 48, height: 48).contentShape(.circle)
                }
                .buttonStyle(.plain)
                .glassEffect(.regular.interactive(), in: .circle)
                .accessibilityLabel("Settings")
            }
        }
    }
}

/// The mark on the left, the one thing that matters now on the right.
private struct CollapsedIsland: View {
    let model: AppModel
    let namespace: Namespace.ID

    private var hasHousing: Bool { model.island.notchWidth > 0 }

    var body: some View {
        HStack(spacing: 0) {
            HStack(spacing: 7) {
                KaleidoMark(mood: model.mood, size: 13).matchedGeometryEffect(id: "mark", in: namespace, properties: .position)
                if model.notices.hasUnseen {
                    Circle().fill(Palette.ember).frame(width: 7, height: 7).transition(.scale).accessibilityLabel("Unseen news")
                }
            }
            .frame(width: hasHousing ? Metrics.wing : nil, alignment: .leading)
            if hasHousing { Color.clear.frame(width: model.island.notchWidth, height: 1) } else { Spacer(minLength: 16) }
            Capped(width: hasHousing ? Metrics.wing : Metrics.statusWidth) {
                // A stack keeps its width when there is nothing to show; a group would vanish.
                ZStack {
                    if model.assistant.isThinking {
                        Bloom(level: 0, echo: 0, isThinking: true, size: 22).accessibilityHidden(false).accessibilityLabel("Thinking…")
                    } else if let feedback = model.assistant.feedback, !feedback.isProblem {
                        Label(feedback.text, systemImage: "checkmark.circle.fill").foregroundStyle(Palette.mint).symbolEffect(
                            .bounce, value: feedback)
                    } else if let notice = model.notices.flash {
                        Label {
                            Text(verbatim: notice.brief).accessibilityLabel(notice.text)
                        } icon: {
                            Image(systemName: notice.symbol).foregroundStyle(notice.color)
                        }
                        .symbolEffect(.bounce, value: notice.id)
                        .id(notice.id)
                    } else {
                        status.id(model.focus)
                    }
                }
            }
            .frame(width: hasHousing ? Metrics.wing : nil, alignment: .trailing)
            .transition(.blurReplace)
        }
        // Without a camera housing the island hugs its content.
        .frame(minWidth: hasHousing ? nil : 2 * Metrics.wing)
        .fixedSize(horizontal: true, vertical: false)
        .padding(.horizontal, 12)
        .font(.system(size: 12, weight: .medium).monospacedDigit())
        .foregroundStyle(.white)
        .lineLimit(1)
    }

    @ViewBuilder private var status: some View {
        switch model.focus {
        case .agentNeedsYou: Text("An agent needs you").foregroundStyle(Palette.ember)
        case .onAir:
            Label {
                if let start = model.recording.startedAt {
                    Text(timerInterval: start...Date.distantFuture, countsDown: false)
                } else if !hasHousing {
                    Text(verbatim: "OBS")
                }
            } icon: {
                Image(systemName: model.studio.state.isLive ? "dot.radiowaves.left.and.right" : "record.circle.fill").symbolEffect(.pulse)
            }
            .foregroundStyle(Palette.ember)
            .accessibilityLabel(model.studio.state.isLive ? "Live" : "Recording")
        case .meeting: meeting
        case .call:
            if let call = model.calls.call {
                Label {
                    Text(verbatim: hasHousing ? "" : call.channel.shortened(to: 24))
                } icon: {
                    Image(systemName: call.isMuted ? "mic.slash.fill" : "headphones").foregroundStyle(call.isMuted ? Palette.ember : Palette.sky)
                }
                .accessibilityLabel(call.isMuted ? "In a call, muted" : "In a call")
            }
        case .timer: timer
        case .downloading:
            Label {
                if let fraction = model.downloads.fraction { Text(fraction, format: .percent.precision(.fractionLength(0))) }
            } icon: {
                Image(systemName: "arrow.down.circle.fill").foregroundStyle(Palette.sky)
            }
            .accessibilityLabel("Downloading a file")
        case .music:
            HStack(spacing: 7) {
                CoverArt(model: model.music, size: 16)
                if !hasHousing, let title = model.music.media?.reading.title { Text(verbatim: title.shortened(to: 30)) }
                Equalizer(height: 11)
            }
        case .agentsWorking:
            Label {
                Text("Working")
            } icon: {
                Image(systemName: "ellipsis").symbolEffect(.variableColor.iterative)
            }.foregroundStyle(.secondary)
        case .awake: awake
        case .idle: EmptyView()
        }
    }

    @ViewBuilder private var meeting: some View {
        if let next = model.day.next {
            TimelineView(.periodic(from: .now, by: 10)) { context in
                let minutes = Int((next.start.date.timeIntervalSince(context.date) / 60).rounded(.up))
                HStack(spacing: 6) {
                    if !hasHousing { Text(verbatim: next.title.shortened(to: 24)) }
                    Group { minutes > 0 ? Text("\(minutes) min") : Text("Now") }.foregroundStyle(Palette.ember).contentTransition(
                        .numericText(countsDown: true))
                }
            }
        }
    }

    @ViewBuilder private var timer: some View {
        switch model.timer.state {
        case .running(let end, _):
            Text(timerInterval: .now...max(.now, end.date), countsDown: true).foregroundStyle(Palette.ember).contentTransition(
                .numericText(countsDown: true))
        case .paused: Image(systemName: "pause.fill").foregroundStyle(Palette.ember).accessibilityLabel("Timer paused")
        case .off: EmptyView()
        }
    }

    @ViewBuilder private var awake: some View {
        if let deadline = model.presence.deadline {
            Text(timerInterval: .now...max(.now, deadline), countsDown: true).foregroundStyle(.secondary)
        } else if model.presence.isPresent {
            Circle().fill(Palette.mint).frame(width: 8, height: 8).accessibilityLabel("You appear available")
        } else {
            Image(systemName: "sun.max.fill").foregroundStyle(.secondary).accessibilityLabel("Awake")
        }
    }
}

private struct ExpandedIsland: View {
    let model: AppModel
    let namespace: Namespace.ID

    var body: some View {
        VStack(spacing: 14) {
            if hasStrip {
                NoticeStrip(model: model.notices, ask: hiddenAsk, open: model.island.show).transition(.blurReplace)
            }
            if isOnAir { RecordingStrip(recording: model.recording, studio: model.studio).transition(.blurReplace) }
            if model.chat.isOpen { ChatStrip(model: model.chat).transition(.blurReplace) }
            if let call = model.calls.call { CallStrip(model: model.calls, call: call).transition(.blurReplace) }
            if !model.downloads.items.isEmpty { DownloadsStrip(model: model.downloads).transition(.blurReplace) }
            if hasShelf { ShelfStrip(model: model.shelf).transition(.blurReplace) }
            page
                .id(model.island.tab)
                .transition(PageTransition(forward: model.island.movesForward))
        }
        .animation(Motion.expand, value: hasStrip)
        .animation(Motion.expand, value: isOnAir)
        .animation(Motion.expand, value: model.chat.isOpen)
        .animation(Motion.expand, value: model.downloads.items.isEmpty)
        .animation(Motion.expand, value: model.calls.call == nil)
        .animation(Motion.expand, value: hasShelf)
        .foregroundStyle(.white)
        .padding(.horizontal, 20)
        .padding(.top, model.island.notchWidth > 0 ? model.island.barHeight + 8 : 18)
        .padding(.bottom, 20)
    }

    private var hiddenAsk: AgentAsk? { model.island.tab == .agents ? nil : model.agents.asks.first }
    private var isOnAir: Bool { model.recording.startedAt != nil || model.studio.isOnAir }
    private var hasShelf: Bool { model.shelf.isTargeted || !model.shelf.files.isEmpty }
    private var hasStrip: Bool { hiddenAsk != nil || !model.notices.all.isEmpty }

    @ViewBuilder private var page: some View {
        switch model.island.tab {
        case .assistant:
            AssistantView(
                model: model.assistant, agents: model.agents, clips: model.clips, mood: model.mood, gaze: model.island.gaze, namespace: namespace)
        case .day: DayView(model: model.day, week: model.week, name: model.presence.settings.name)
        case .music: MusicView(model: model.music, lyrics: model.lyrics, mixer: model.mixer)
        case .timer: TimerView(model: model.timer)
        case .presence: PresenceView(model: model.presence, controls: model.controls)
        case .agents: AgentsView(model: model.agents)
        }
    }
}

extension String {
    /// Cuts between words when it can, and shows that something is missing.
    func shortened(to limit: Int) -> String {
        guard count > limit else { return self }
        let head = prefix(limit)
        let isWhole = self[head.endIndex].isWhitespace
        let words = isWhole ? head : head[..<(head.lastIndex(where: \.isWhitespace) ?? head.endIndex)]
        // A very long first word is cut anyway.
        let kept = words.count * 2 > limit ? words : head
        return kept.trimmingCharacters(in: .whitespaces.union(.punctuationCharacters)) + "…"
    }
}
