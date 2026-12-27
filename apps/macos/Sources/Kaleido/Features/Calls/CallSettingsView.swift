import KaleidoCore
import SwiftUI

/// Connects Kaleido to the Discord app on this Mac.
struct CallSettingsView: View {
    /// Feature state.
    @Bindable var model: CallModel
    private static let portal = URL(string: "https://discord.com/developers/applications")
    private static let redirect = "http://127.0.0.1"

    var body: some View {
        Section {
            TextField("Application ID", text: $model.appID).disabled(model.link == .on || model.link == .connecting)
            LabeledContent {
                switch model.link {
                case .on: Button("Disconnect", role: .destructive, action: model.disconnect)
                case .connecting: Button("Cancel", action: model.disconnect)
                case .off, .failed: Button("Connect") { Task { await model.connect(asking: true) } }.disabled(model.appID.isEmpty)
                }
            } label: {
                switch model.link {
                case .off: model.isAllowed ? Text("Waiting for Discord to open") : Text("Discord")
                case .connecting: Text("Allow it in Discord…")
                case .on: Label("Connected", systemImage: "checkmark.circle.fill").foregroundStyle(Palette.mint)
                case .failed(let reason): Text(verbatim: reason).foregroundStyle(Palette.ember)
                }
            }
            if model.link == .off, model.isAllowed { Button("Forget the permission", role: .destructive, action: model.disconnect) }
        } header: {
            Text(verbatim: "Discord")
        } footer: {
            Text(
                "See your call on the island, and mute, deafen or leave from there or by voice. Kaleido asks only for your voice settings, never for messages."
            )
        }
        if model.link != .on {
            Section {
                if let portal = Self.portal { Link("Create an application in Discord", destination: portal) }
                LabeledContent("Redirect to add in OAuth2") { Text(verbatim: Self.redirect).textSelection(.enabled) }
                LabeledContent("Public Client") { Text("On") }
            } header: {
                Text("Before you connect")
            } footer: {
                Text(
                    "Discord opens this door only to applications it has approved, or to their owner. Until it approves Kaleido, you use your own, for free."
                )
            }
        }
        Section {
        } footer: {
            Text("In any other app, say “mute my microphone”. It turns the microphone off for the whole Mac.")
        }
    }
}
