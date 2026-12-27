import SwiftUI

/// The Twitch channel whose chat is shown.
struct ChatSettingsView: View {
    /// Feature state.
    let model: ChatModel
    @State private var text: String
    @State private var isWrong = false
    @FocusState private var isWriting: Bool

    /// Starts from the channel in use.
    init(model: ChatModel) {
        self.model = model
        _text = State(initialValue: model.channel)
    }

    var body: some View {
        Section {
            TextField("Your channel", text: $text, prompt: Text("Name or link")).focused($isWriting).onSubmit(save)
                .onChange(of: isWriting) { if !isWriting { save() } }
            if isWrong { Text("That is not a Twitch channel.").foregroundStyle(Palette.ember) }
        } header: {
            Text(verbatim: "Twitch")
        } footer: {
            Text(
                "The chat appears when you go live with OBS, or when you say “show the Twitch chat”. Kaleido reads it without your account and cannot write."
            )
        }
    }

    private func save() {
        isWrong = !model.use(channel: text)
        if !isWrong { text = model.channel }
    }
}
