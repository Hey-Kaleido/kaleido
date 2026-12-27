import SwiftUI

/// The version that runs, the one that waits and how to get it.
struct UpdatesSettingsView: View {
    /// Updates of the app.
    @Bindable var model: UpdatesModel

    var body: some View {
        Section {
            LabeledContent {
                action
            } label: {
                Text("Version \(model.version)")
                status
                if let notes = model.waiting?.notes { Link("What's new", destination: notes).font(.callout) }
            }
            if let problem = model.problem { Text(problem).foregroundStyle(Palette.ember) }
            Toggle(isOn: $model.checksDaily) {
                Text("Look for new versions once a day")
                Text("Kaleido asks GitHub, which sees your internet address and nothing else.")
            }
        }
    }

    @ViewBuilder private var status: some View {
        switch model.stage {
        case .idle: EmptyView()
        case .checking: Text("Looking for a new version…")
        case .current: Text("This is the newest version.")
        case .available(let update): Text("Kaleido \(update.version) is ready to download.")
        case .installing(let update, _): Text("Getting Kaleido \(update.version)…")
        case .installed(let update): Text("Kaleido \(update.version) is installed. Restart to use it.")
        }
    }

    @ViewBuilder private var action: some View {
        switch model.stage {
        case .idle, .current: Button("Check for Updates", action: model.check)
        case .checking: ProgressView().controlSize(.small)
        case .available(let update): Button("Update (\(update.size.formatted(.byteCount(style: .file))))", action: model.install)
        case .installing(_, let fraction):
            HStack(spacing: 10) {
                ProgressView(value: fraction).frame(width: 110)
                Button("Cancel", action: model.cancel)
            }
        case .installed: Button("Restart Kaleido", action: model.relaunch)
        }
    }
}

/// Menu item that looks for a new version and shows it in Settings.
struct UpdatesMenuItem: View {
    /// Updates of the app.
    let model: UpdatesModel
    @Environment(\.openSettings) private var openSettings

    var body: some View {
        Button(action: show) {
            if let update = model.waiting { Text("Update to \(update.version)…") } else { Text("Check for Updates…") }
        }
    }

    private func show() {
        UserDefaults.standard.set(SettingsPage.general.rawValue, forKey: SettingsPage.key)
        model.check()
        NSApp.activate()
        openSettings()
    }
}
