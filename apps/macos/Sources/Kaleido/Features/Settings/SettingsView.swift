import AppKit
import KaleidoCore
import ServiceManagement
import SwiftUI

/// Areas of the settings window. Other screens can open one directly.
enum SettingsPage: String, CaseIterable {
    case general, appearance, assistant, presence, connections, about
    /// Where the open page is remembered.
    static let key = "settings.page"

    fileprivate var title: LocalizedStringKey {
        switch self {
        case .general: "General"
        case .appearance: "Appearance"
        case .assistant: "Assistant"
        case .presence: "Presence"
        case .connections: "Connections"
        case .about: "About"
        }
    }

    fileprivate var symbol: String {
        switch self {
        case .general: "gearshape"
        case .appearance: "paintbrush"
        case .assistant: "sparkles"
        case .presence: "sun.max"
        case .connections: "link"
        case .about: "info.circle"
        }
    }
}

/// A screen inside an area, reached from one of its rows.
private enum SettingsDetail: Hashable {
    case discord, obs, twitch, weather
    case document(LegalDocument)

    var title: Text {
        switch self {
        case .discord: Text(verbatim: "Discord")
        case .obs: Text(verbatim: "OBS")
        case .twitch: Text(verbatim: "Twitch")
        case .weather: Text("Weather")
        case .document(let document): Text(document.title)
        }
    }
}

/// Preferences: a sheet of glass with areas on a floating sidebar and one page beside it. Setup screens open from their row.
struct SettingsView: View {
    /// Whole app state.
    let model: AppModel
    @AppStorage(SettingsPage.key) private var page = SettingsPage.general
    @State private var opened: SettingsDetail?
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    /// Taller than the window's toolbar, which blurs any scroll view that touches it.
    private static let header: CGFloat = 60

    var body: some View {
        HStack(spacing: 0) {
            sidebar
            VStack(alignment: .leading, spacing: 0) {
                header
                ZStack { detail.id(Place(page: page, opened: opened)).transition(PageTransition(forward: opened != nil)) }
                    .formStyle(.grouped).scrollContentBackground(.hidden).scrollEdgeEffectHidden(true, for: .top).buttonStyle(.glass)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
        .frame(maxHeight: .infinity)
        .background { GlassSheet() }
        .ignoresSafeArea()
        .frame(width: 740, height: 520)
        // An inactive window would blur the title behind an empty toolbar.
        .toolbar(removing: .title)
        .toolbarBackgroundVisibility(.hidden, for: .windowToolbar)
        .animation(Motion.pick(Motion.content, reduce: reduceMotion), value: opened)
        .animation(Motion.pick(Motion.content, reduce: reduceMotion), value: page)
        .onChange(of: page) { opened = nil }
    }

    private struct Place: Hashable {
        let page: SettingsPage
        let opened: SettingsDetail?
    }

    private var header: some View {
        HStack(spacing: 6) {
            if opened != nil {
                Button {
                    opened = nil
                } label: {
                    Image(systemName: "chevron.left").font(.body.weight(.semibold)).frame(width: 28, height: 28).contentShape(.circle)
                }
                .buttonStyle(.plain).keyboardShortcut("[", modifiers: .command).accessibilityLabel("Back").transition(.blurReplace)
            }
            (opened?.title ?? Text(page.title)).font(.title3.weight(.semibold)).accessibilityAddTraits(.isHeader)
                .contentTransition(.interpolate)
        }
        .padding(.leading, opened == nil ? 28 : 18).frame(height: Self.header)
    }

    /// Fixed width on purpose: `NavigationSplitView` shrinks its column inside a settings window.
    private var sidebar: some View {
        VStack(spacing: 0) {
            List(selection: Binding<SettingsPage?>(get: { page }, set: { page = $0 ?? page })) {
                ForEach(SettingsPage.allCases, id: \.self) { area in
                    Label {
                        Text(area.title)
                    } icon: {
                        Image(systemName: area.symbol).foregroundStyle(.secondary)
                    }.padding(.vertical, 4).tag(area)
                }
            }
            .listStyle(.sidebar).scrollContentBackground(.hidden).scrollDisabled(true)
            SupportLink().padding(8)
        }
        .padding(.top, 40)
        .frame(width: 204)
        .glassEffect(.regular, in: .rect(cornerRadius: 18, style: .continuous))
        .padding(8)
    }

    @ViewBuilder private var detail: some View {
        switch opened {
        case .discord: Form { CallSettingsView(model: model.calls) }
        case .obs: Form { StudioSettingsView(model: model.studio) }
        case .twitch: Form { ChatSettingsView(model: model.chat) }
        case .weather: Form { WeatherSettingsView(model: model.weather) }
        case .document(let document): LegalView(document: document)
        case nil: area
        }
    }

    @ViewBuilder private var area: some View {
        switch page {
        case .general: GeneralSettings(model: model.presence, clips: model.clips)
        case .appearance: AppearanceSettings(presence: model.presence, desktop: model.desktop)
        case .assistant:
            Form {
                BrainSettingsView(model: model.brain)
                SpeechSettingsView(model: model.speech)
            }
        case .presence: PresenceSettings(model: model.presence)
        case .connections: ConnectionSettings(model: model, presence: model.presence) { opened = $0 }
        case .about: AboutSettings(updates: model.updates) { opened = .document($0) }
        }
    }
}

private struct GeneralSettings: View {
    @Bindable var model: PresenceModel
    @Bindable var clips: ClipsModel
    @State private var opensAtLogin = SMAppService.mainApp.status == .enabled
    @State private var problem: String?

    var body: some View {
        Form {
            Section {
                TextField("What should I call you?", text: $model.settings.name)
                LanguageRow()
                Toggle("Open at login", isOn: Binding(get: { opensAtLogin }, set: setLogin))
                if let problem { Text(problem).foregroundStyle(Palette.ember) }
            }
            Section("Shortcuts") {
                LabeledContent("Open Kaleido") { Text(verbatim: "⌃⌥⌘K") }
                LabeledContent {
                    Text("Hold ⌃⌥⌘K")
                } label: {
                    Hinted("Talk", hint: "Write in \(LanguageRow.names). Speak in the ones your Mac's settings have.")
                }
                Toggle(isOn: $model.settings.talkWithRightOption) {
                    Hinted(
                        "Talk by holding the right ⌥ key too",
                        hint: "macOS only lets Kaleido notice that key with Accessibility access. What you type is never stored.")
                }
                if model.settings.talkWithRightOption, !model.authorized {
                    Button("Allow Accessibility Access…") { SystemSettings.open(.accessibility) }
                }
                Toggle("Keep the Mac awake with ⌃⌥⌘A", isOn: $model.settings.awakeShortcut)
                Toggle("Mute the microphone with ⌃⌥⌘M", isOn: $model.settings.microphoneShortcut)
            }
            Section {
                Toggle("Greet me with my day, once a day", isOn: $model.settings.dailyBrief)
                Toggle("Remember the last texts I copy, until I quit", isOn: $clips.isOn)
                Toggle("Play sounds", isOn: $model.settings.sounds)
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

private struct AppearanceSettings: View {
    @Bindable var presence: PresenceModel
    let desktop: DesktopModel

    var body: some View {
        Form {
            Section("Island") {
                VStack(alignment: .leading, spacing: 8) {
                    Text("Color of the open island")
                    ThemePicker(selection: $presence.settings.theme)
                }
                VStack(alignment: .leading, spacing: 8) {
                    Hinted("Pieces on the island", hint: "Press one to take it off or bring it back. The focus timer is on the Today page.")
                    ModuleRow(selection: $presence.settings.modules)
                }
                Toggle("Show the progress of downloads", isOn: $presence.settings.showsDownloads)
            }
            DesktopSettingsView(model: desktop)
        }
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
                if model.settings.presenceEnabled {
                    Picker("Move the pointer after", selection: $model.settings.presenceIdleSeconds) {
                        ForEach([UInt32(30), 60, 120, 240], id: \.self) { seconds in
                            Text(Duration.seconds(Int(seconds)).formatted(.units(allowed: [.minutes, .seconds], width: .wide))).tag(seconds)
                        }
                    }
                }
            } footer: {
                Text(
                    "The Mac stays awake during these hours. When you are idle, Kaleido moves the pointer one pixel and back so chat apps see you as active. Check that your company allows it."
                )
            }
            Section {
                Toggle("Keep the Mac awake while these apps are open", isOn: $model.settings.appRulesEnabled)
                if model.settings.appRulesEnabled { apps }
                Toggle("Keep the display on too", isOn: $model.settings.keepDisplayAwake)
            }
            Section {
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

private struct ConnectionSettings: View {
    let model: AppModel
    @Bindable var presence: PresenceModel
    let open: (SettingsDetail) -> Void

    private var agents: AgentsModel { model.agents }

    var body: some View {
        Form {
            Section("Agents") {
                ForEach(agents.available, id: \.self) { ConnectionRow(model: agents, kind: $0, isBrief: true) }
                if agents.available.isEmpty { Text("No compatible agents are installed on this Mac.").foregroundStyle(.secondary) }
                if let problem = agents.problem { Text(problem).foregroundStyle(Palette.ember) }
                if !agents.connected.isEmpty { Toggle("Keep the Mac awake while they work", isOn: $presence.settings.agentsKeepAwake) }
            }
            Section("Apps") {
                SettingsRow(symbol: "headphones", title: Text(verbatim: "Discord"), value: state(model.calls.link == .on)) { open(.discord) }
                SettingsRow(symbol: "record.circle", title: Text(verbatim: "OBS"), value: state(model.studio.link == .on)) { open(.obs) }
                SettingsRow(
                    symbol: "bubble.left.and.bubble.right", title: Text(verbatim: "Twitch"),
                    value: model.chat.channel.isEmpty ? Text("Set Up") : Text(verbatim: model.chat.channel)
                ) { open(.twitch) }
                SettingsRow(
                    symbol: "cloud.sun", title: Text("Weather"), value: model.weather.town.map { Text(verbatim: $0.name) } ?? Text("Set Up")
                ) { open(.weather) }
            }
        }
    }

    private func state(_ isOn: Bool) -> Text { isOn ? Text("Connected") : Text("Set Up") }
}

private struct AboutSettings: View {
    let updates: UpdatesModel
    let read: (LegalDocument) -> Void

    var body: some View {
        Form {
            UpdatesSettingsView(model: updates)
            Section {
                ForEach(LegalDocument.allCases, id: \.self) { document in
                    SettingsRow(symbol: document.symbol, title: Text(document.title)) { read(document) }
                }
                SettingsRow(symbol: "doc.text", title: Text("Kaleido license")) { LegalView.open("LICENSE") }
                SettingsRow(symbol: "shippingbox", title: Text("Open-source licenses")) { LegalView.open("third-party.txt") }
            }
        }
    }
}

/// One line that opens another screen, with its state on the right.
private struct SettingsRow: View {
    let symbol: String
    let title: Text
    var value: Text?
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            HStack(spacing: 12) {
                Image(systemName: symbol).foregroundStyle(.secondary).frame(width: 20)
                title
                Spacer(minLength: 8)
                value?.foregroundStyle(.secondary).lineLimit(1)
                Image(systemName: "chevron.right").font(.caption.weight(.semibold)).foregroundStyle(.tertiary).accessibilityHidden(true)
            }
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
    }
}

extension LegalDocument {
    fileprivate var symbol: String {
        switch self {
        case .privacy: "hand.raised"
        case .security: "lock"
        case .terms: "doc.plaintext"
        }
    }
}
