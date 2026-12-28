import SwiftUI

/// The Twitch channel whose chat is shown.
struct ChatSettingsView: View {
    /// Feature state.
    let model: ChatModel
    @State private var text: String
    @State private var isWrong = false

    /// Starts from the channel in use.
    init(model: ChatModel) {
        self.model = model
        _text = State(initialValue: model.channel)
    }

    var body: some View {
        Section {
            TextField("Your channel", text: $text, prompt: Text("Name or link")).onSubmit(connect)
            LabeledContent {
                if model.isOpen && text == model.channel {
                    Button("Disconnect", role: .destructive) { _ = model.show(false) }
                } else {
                    Button("Connect", action: connect).disabled(text.trimmingCharacters(in: .whitespaces).isEmpty)
                }
            } label: {
                switch model.link {
                case .off: Text(verbatim: "Twitch")
                case .connecting: ProgressView().controlSize(.small)
                case .on: Label("Connected", systemImage: "checkmark.circle.fill").foregroundStyle(Palette.mint)
                case .failed(let reason): Text(verbatim: reason).foregroundStyle(Palette.ember)
                }
            }
            if isWrong { Text("That is not a Twitch channel.").foregroundStyle(Palette.ember) }
        } footer: {
            Text(
                "The chat appears when you go live with OBS, or when you say “show the Twitch chat”. Kaleido reads it without your account and cannot write."
            )
        }
    }

    private func connect() {
        isWrong = !model.use(channel: text)
        if !isWrong {
            text = model.channel
            _ = model.show(true)
        }
    }
}
