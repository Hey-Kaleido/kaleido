import KaleidoCore
import SwiftUI

/// Chooses who answers: this Mac, the user's own key or Claude Code.
struct BrainSettingsView: View {
    /// Feature state.
    @Bindable var model: BrainModel
    @State private var key = ""
    private static let claudeModels = [
        ("claude-opus-5-6", "Claude Opus 5.6"), ("claude-sonnet-5-6", "Claude Sonnet 5.6"), ("claude-haiku-5-5", "Claude Haiku 5.5"),
    ]
    private static let servers = [
        ("OpenAI", "https://api.openai.com/v1"), ("OpenRouter", "https://openrouter.ai/api/v1"), ("Ollama", "http://localhost:11434/v1"),
        ("LM Studio", "http://localhost:1234/v1"),
    ]

    var body: some View {
        Section {
            Picker("Who answers", selection: $model.settings.provider) {
                Text("Apple Intelligence, on this Mac").tag(BrainProvider.onDevice)
                Text("Claude Code on this Mac").tag(BrainProvider.claudeCode)
                Text("Claude, with an API key").tag(BrainProvider.claude)
                Text("OpenAI or another server").tag(BrainProvider.compatible)
                Text("Only built-in commands").tag(BrainProvider.off)
            }
            switch model.settings.provider {
            case .off, .onDevice: EmptyView()
            case .claudeCode: claudeModel
            case .claude:
                claudeModel
                keyRow
                if !model.hasKey, let console = URL(string: "https://platform.claude.com/settings/keys") {
                    Link("Get a key from Anthropic", destination: console)
                }
            case .compatible:
                TextField("Address", text: $model.settings.address)
                Menu("Choose a server") { ForEach(Self.servers, id: \.1) { name, address in Button(name) { model.settings.address = address } } }
                if model.host == nil {
                    Text("The address must start with https://, unless the server is on this Mac.").foregroundStyle(Palette.ember)
                } else {
                    keyRow
                    compatibleModel
                }
            }
            if ![.off, .onDevice].contains(model.settings.provider) { status }
        } footer: {
            switch model.settings.provider {
            case .off: Text("Reminders, events, timers and music work without a model. A model answers everything else.")
            case .onDevice where model.canAnswerLocally:
                Text("Free and without a key. Your questions never leave this Mac. For harder ones, a larger model answers better.")
            case .onDevice:
                Text("Turn on Apple Intelligence in System Settings to use it. It needs a Mac with Apple silicon.")
            case .claudeCode:
                Text(
                    "Uses your plan and its limits. It also works with “claude setup-token”: save the token in your shell profile as CLAUDE_CODE_OAUTH_TOKEN. Kaleido never sees it."
                )
            case .claude, .compatible:
                Text("Your key stays in the Keychain of this Mac and is sent only to \(model.host ?? "—"), which bills you directly.")
            }
        }
    }

    private var claudeModel: some View {
        Picker("Model", selection: $model.settings.claudeModel) { ForEach(Self.claudeModels, id: \.0) { Text(verbatim: $0.1).tag($0.0) } }
    }

    @ViewBuilder private var keyRow: some View {
        if model.hasKey {
            LabeledContent("API key") {
                HStack {
                    Label("In your Keychain", systemImage: "key.fill").foregroundStyle(.secondary)
                    Button("Remove", role: .destructive, action: model.removeKey)
                }
            }
        } else {
            HStack {
                SecureField(model.isLocal ? "API key, if it needs one" : "API key", text: $key).onSubmit(save)
                Button("Save", action: save).disabled(key.isEmpty || model.check == .running)
            }
        }
    }

    @ViewBuilder private var compatibleModel: some View {
        if model.models.isEmpty {
            TextField("Model", text: $model.settings.compatibleModel)
        } else {
            Picker("Model", selection: $model.settings.compatibleModel) {
                if !model.models.contains(model.settings.compatibleModel) {
                    Text(model.settings.compatibleModel.isEmpty ? String(localized: "Choose one") : model.settings.compatibleModel).tag(
                        model.settings.compatibleModel)
                }
                ForEach(model.models, id: \.self) { Text(verbatim: $0).tag($0) }
            }
        }
    }

    private var status: some View {
        LabeledContent {
            Button("Check") { Task { await model.verify() } }.disabled(model.check == .running || !model.canCheck)
        } label: {
            switch model.check {
            case .none: Text("Connection")
            case .running: ProgressView().controlSize(.small)
            case .works: Label("It works", systemImage: "checkmark.circle.fill").foregroundStyle(Palette.mint)
            case .failed(let reason): Text(verbatim: reason).foregroundStyle(Palette.ember)
            }
        }
    }

    private func save() {
        let typed = key
        key = ""
        Task { await model.save(key: typed) }
    }
}
