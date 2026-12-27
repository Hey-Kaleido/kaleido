import AppKit
import KaleidoCore
import ServiceManagement
import SwiftUI

/// Areas of the settings window. Other screens can open one directly.
enum SettingsPage: String, CaseIterable {
    case general, assistant, presence, desktop, calls, recording, agents, privacy
    /// Where the open page is remembered.
    static let key = "settings.page"

    fileprivate var look: (symbol: String, color: Color, title: LocalizedStringKey, note: LocalizedStringKey) {
        switch self {
        case .general: ("gearshape.fill", Palette.ember, "General", "Name, pieces and shortcuts")
        case .assistant: ("sparkles", Palette.ember, "Assistant", "Who answers, and how")
        case .presence: ("sun.max.fill", Palette.sun, "Presence", "Work hours and awake Mac")
        case .desktop: ("macwindow", Palette.blush, "Desktop", "Widgets and wallpaper")
        case .calls: ("headphones", Palette.sky, "Calls", "Discord and your microphone")
        case .recording: ("record.circle", Palette.ember, "Recording", "Your screen, OBS and Twitch")
        case .agents: ("terminal.fill", Palette.mint, "Agents", "Claude Code, Cursor and more")
        case .privacy: ("hand.raised.fill", Palette.sky, "Privacy", "Your data, your keys, terms")
        }
    }
}

/// Preferences: a sheet of glass with areas on a floating sidebar and one page beside it. Rare options wait under "More options".
struct SettingsView: View {
    /// Whole app state.
    let model: AppModel
    @AppStorage(SettingsPage.key) private var page = SettingsPage.general
    /// Taller than the window's toolbar, which blurs any scroll view that touches it.
    private static let header: CGFloat = 68

    private var presence: PresenceModel { model.presence }

    var body: some View {
        HStack(spacing: 0) {
            sidebar
            VStack(alignment: .leading, spacing: 0) {
                Text(page.look.title).font(.title2.weight(.semibold)).accessibilityAddTraits(.isHeader)
                    .padding(.leading, 28).padding(.top, 8).frame(height: Self.header)
                detail.formStyle(.grouped).scrollContentBackground(.hidden).buttonStyle(.glass)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
        .frame(maxHeight: .infinity)
        .background { GlassSheet() }
        .ignoresSafeArea()
        .frame(width: 800, height: 520)
    }

    /// Fixed width on purpose: `NavigationSplitView` shrinks its column inside a settings window.
    private var sidebar: some View {
        VStack(spacing: 0) {
            List(selection: Binding<SettingsPage?>(get: { page }, set: { page = $0 ?? page })) {
                ProfileRow(name: presence.settings.name).tag(SettingsPage.general)
                Section {
                    ForEach(SettingsPage.allCases.filter { $0 != .general }, id: \.self) { SidebarRow(page: $0).tag($0) }
                }
            }
            .listStyle(.sidebar).scrollContentBackground(.hidden).scrollDisabled(true)
            SupportLink().padding(10)
        }
        .padding(.top, 36)
        .frame(width: 256)
        .glassEffect(.regular, in: .rect(cornerRadius: 18, style: .continuous))
        .padding(8)
    }

    @ViewBuilder private var detail: some View {
        switch page {
        case .general: GeneralSettings(model: presence, clips: model.clips, updates: model.updates)
        case .assistant:
            Form {
                BrainSettingsView(model: model.brain)
                SpeechSettingsView(model: model.speech)
            }
        case .presence: PresenceSettings(model: presence)
        case .desktop: Form { DesktopSettingsView(model: model.desktop) }
        case .agents: Form { AgentSettings(agents: model.agents, presence: presence) }
        case .calls: Form { CallSettingsView(model: model.calls) }
        case .recording:
            Form {
                StudioSettingsView(model: model.studio)
                ChatSettingsView(model: model.chat)
            }
        case .privacy: LegalView()
        }
    }
}

/// The user on top of the sidebar; opens the general page.
private struct ProfileRow: View {
    let name: String

    var body: some View {
        HStack(spacing: 12) {
            ZStack {
                Circle().fill(.black)
                KaleidoMark(mood: .awake, size: 22)
            }
            .frame(width: 44, height: 44)
            VStack(alignment: .leading, spacing: 2) {
                Group { name.isEmpty ? Text("You") : Text(verbatim: name) }.font(.headline).lineLimit(1)
                Text(SettingsPage.general.look.note).font(.caption).foregroundStyle(.secondary).lineLimit(1)
            }
        }
        .padding(.vertical, 6)
    }
}

private struct SidebarRow: View {
    let page: SettingsPage

    var body: some View {
        HStack(spacing: 12) {
            Image(systemName: page.look.symbol).font(.system(size: 14, weight: .semibold)).foregroundStyle(page.look.color)
                .frame(width: 30, height: 30).background(page.look.color.opacity(0.16), in: .circle)
            VStack(alignment: .leading, spacing: 1) {
                Text(page.look.title).font(.body.weight(.medium))
                Text(page.look.note).font(.caption).foregroundStyle(.secondary).lineLimit(1)
            }
        }
        .padding(.vertical, 5)
    }
}

private struct GeneralSettings: View {
    @Bindable var model: PresenceModel
    @Bindable var clips: ClipsModel
    let updates: UpdatesModel
    @State private var opensAtLogin = SMAppService.mainApp.status == .enabled
    @State private var problem: String?

    var body: some View {
        Form {
            Section {
                TextField("What should I call you?", text: $model.settings.name)
                Toggle("Open at login", isOn: Binding(get: { opensAtLogin }, set: setLogin))
                if let problem { Text(problem).foregroundStyle(Palette.ember) }
                LanguageRow()
                LabeledContent("Color of the open island") { ThemePicker(selection: $model.settings.theme) }
                LabeledContent("Pieces on the island") { ModuleRow(selection: $model.settings.modules) }
            }
            Section {
                LabeledContent("Open Kaleido") { Text(verbatim: "⌃⌥⌘K") }
                LabeledContent("Talk") { Text("Hold ⌃⌥⌘K") }
            } footer: {
                Text("Write in \(LanguageRow.names). Speak in the ones your Mac's settings have.")
            }
            UpdatesSettingsView(model: updates)
            Section {
                MoreOptions {
                    Toggle("Greet me with my day, once a day", isOn: $model.settings.dailyBrief)
                    Toggle("Remember the last texts I copy, until I quit", isOn: $clips.isOn)
                    Toggle("Show the progress of downloads", isOn: $model.settings.showsDownloads)
                    Toggle("Play sounds", isOn: $model.settings.sounds)
                    Toggle("Talk by holding the right ⌥ key too", isOn: $model.settings.talkWithRightOption)
                    if model.settings.talkWithRightOption, !model.authorized {
                        Text("macOS only lets Kaleido notice that key with Accessibility access. What you type is never stored.")
                            .foregroundStyle(.secondary)
                        Button("Allow Accessibility Access…") { SystemSettings.open(.accessibility) }
                    }
                }
            }
        }
    }

    private func setLogin(_ enabled: Bool) {
        do {
            enabled ? try SMAppService.mainApp.register() : try SMAppService.mainApp.unregister()
            problem = nil
        } catch {
            problem = String(localized: "macOS did not allow it. \(error.localizedDescription)")
        }
        opensAtLogin = SMAppService.mainApp.status == .enabled
    }
}

private struct PresenceSettings: View {
    @Bindable var model: PresenceModel
    @State private var choosingApp = false
    private static let lengths: [UInt32] = [15, 30, 45, 60, 90, 120, 180, 240, 480]
    private static let mostShown = 4

    var body: some View {
        Form {
            Section {
                Toggle("My work hours", isOn: $model.settings.workHoursEnabled)
                WorkdayFields(model: model)
            } footer: {
                Text(
                    "The Mac stays awake during these hours. When you are idle, Kaleido moves the pointer one pixel and back so chat apps see you as active. Check that your company allows it."
                )
            }
            Section {
                Toggle("Keep the Mac awake while these apps are open", isOn: $model.settings.appRulesEnabled)
                if model.settings.appRulesEnabled { apps }
                MoreOptions {
                    Toggle("Keep the display on too", isOn: $model.settings.keepDisplayAwake)
                    Toggle("Turn on and off with ⌃⌥⌘A", isOn: $model.settings.awakeShortcut)
                    Toggle("Mute the microphone with ⌃⌥⌘M", isOn: $model.settings.microphoneShortcut)
                    Picker("Move the pointer after", selection: $model.settings.presenceIdleSeconds) {
                        ForEach([UInt32(30), 60, 120, 240], id: \.self) { seconds in
                            Text(Duration.seconds(Int(seconds)).formatted(.units(allowed: [.minutes, .seconds], width: .wide))).tag(seconds)
                        }
                    }
                    Picker("Extend by", selection: $model.settings.extendMinutes) {
                        ForEach([UInt32(5), 10, 15, 30, 60], id: \.self) { Text(verbatim: length($0)).tag($0) }
                    }
                    LabeledContent("Lengths on the island") {
                        Menu(shownLengths) {
                            ForEach(Self.lengths, id: \.self) { minutes in
                                Toggle(length(minutes), isOn: isShown(minutes))
                                    .disabled(!model.settings.spanMinutes.contains(minutes) && model.settings.spanMinutes.count >= Self.mostShown)
                            }
                        }
                        .fixedSize()
                    }
                }
            }
        }
        .fileImporter(isPresented: $choosingApp, allowedContentTypes: [.application]) { result in
            guard let url = try? result.get(), let id = Bundle(url: url)?.bundleIdentifier else { return }
            guard !model.settings.appRules.contains(where: { $0.appId == id }) else { return }
            model.settings.appRules.append(AppRule(appId: id, name: url.deletingPathExtension().lastPathComponent))
        }
    }

    @ViewBuilder private var apps: some View {
        ForEach(model.settings.appRules, id: \.appId) { rule in
            LabeledContent(rule.name) { Button("Remove", role: .destructive) { model.settings.appRules.removeAll { $0.appId == rule.appId } } }
        }
        Menu("Add App…") {
            ForEach(openApps, id: \.appId) { rule in Button(rule.name) { model.settings.appRules.append(rule) } }
            Divider()
            Button("Choose Another…") { choosingApp = true }
        }
    }

    private var shownLengths: String {
        model.settings.spanMinutes.map { Duration.seconds(Int($0) * 60).formatted(.units(allowed: [.hours, .minutes], width: .narrow)) }
            .joined(separator: ", ")
    }

    private func length(_ minutes: UInt32) -> String {
        Duration.seconds(Int(minutes) * 60).formatted(.units(allowed: [.hours, .minutes], width: .wide))
    }

    private func isShown(_ minutes: UInt32) -> Binding<Bool> {
        Binding(
            get: { model.settings.spanMinutes.contains(minutes) },
            set: { on in
                let others = model.settings.spanMinutes.filter { $0 != minutes }
                model.settings.spanMinutes = (on ? others + [minutes] : others).sorted()
            })
    }

    private var openApps: [AppRule] {
        let taken = Set(model.settings.appRules.map(\.appId) + [Bundle.main.bundleIdentifier ?? ""])
        let apps = NSWorkspace.shared.runningApplications.filter { $0.activationPolicy == .regular }
        return apps.compactMap { app in
            guard let id = app.bundleIdentifier, !taken.contains(id) else { return nil }
            return AppRule(appId: id, name: app.localizedName ?? id)
        }
        .sorted { $0.name.localizedStandardCompare($1.name) == .orderedAscending }
    }
}

private struct AgentSettings: View {
    let agents: AgentsModel
    @Bindable var presence: PresenceModel

    var body: some View {
        Section {
            ForEach(agents.available, id: \.self) { ConnectionRow(model: agents, kind: $0) }
            if agents.available.isEmpty { Text("No compatible agents are installed on this Mac.").foregroundStyle(.secondary) }
            if let problem = agents.problem { Text(problem).foregroundStyle(Palette.ember) }
            if !agents.connected.isEmpty { Toggle("Keep the Mac awake while they work", isOn: $presence.settings.agentsKeepAwake) }
        }
    }
}
