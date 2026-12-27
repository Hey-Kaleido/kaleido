import SwiftUI

/// How screen recording works, and the connection with OBS.
struct StudioSettingsView: View {
    /// Feature state.
    @Bindable var model: StudioModel
    @State private var password = ""

    private var isBusy: Bool { model.link == .on || model.link == .connecting }

    var body: some View {
        Section {
            LabeledContent("Your screen") { Text("Say “record the screen”") }
        } footer: {
            Text(
                "macOS asks what to record each time: a window, an app or a whole screen. The file has the sound of the Mac, not your microphone, and stays in Movies, Kaleido."
            )
        }
        Section {
            TextField("Port", value: $model.port, format: .number.grouping(.never)).disabled(isBusy)
            if !isBusy { SecureField("Password", text: $password, prompt: Text("From OBS")).onSubmit(connect) }
            LabeledContent {
                if isBusy { Button("Disconnect", role: .destructive, action: model.disconnect) } else { Button("Connect", action: connect) }
            } label: {
                switch model.link {
                case .off: Text(verbatim: "OBS")
                case .connecting: Text("Looking for OBS…")
                case .on: Label("Connected", systemImage: "checkmark.circle.fill").foregroundStyle(Palette.mint)
                case .failed(let reason): Text(verbatim: reason).foregroundStyle(Palette.ember)
                }
            }
        } header: {
            Text(verbatim: "OBS")
        } footer: {
            Text(
                "In OBS open Tools, WebSocket Server Settings, turn it on and copy the password from there. Going live always waits for your yes.")
        }
    }

    private func connect() {
        let entered = password
        password = ""
        Task { await model.connect(password: entered) }
    }
}
