import KaleidoCore
import KaleidoPorts
import SwiftUI

/// Chooses whether answers are said out loud, and how.
struct SpeechSettingsView: View {
    /// Feature state.
    @Bindable var model: SpeechModel
    private static let license = URL(string: "https://huggingface.co/Supertone/supertonic-2/blob/main/LICENSE")
    private static let speeds: [(UInt8, LocalizedStringKey)] = [(80, "Slow"), (100, "Normal"), (120, "Fast")]

    var body: some View {
        Section {
            Toggle("Answer out loud when I ask by voice", isOn: $model.settings.enabled)
            if model.settings.enabled {
                Picker("Voice", selection: $model.settings.voice) {
                    Text("Automatic").tag("")
                    ForEach(model.voices, id: \.id) { voice in name(voice).tag(voice.id) }
                }
                natural
                Picker("Speed", selection: $model.settings.speed) { ForEach(Self.speeds, id: \.0) { Text($0.1).tag($0.0) } }
                    .pickerStyle(.segmented)
                Button(model.isSpeaking ? "Stop" : "Listen to a sample") { if !model.stop() { Task { await model.tryOut() } } }
            }
        } footer: {
            Text("Speaks on your Mac, without the internet. It stays silent in calls, during your events and when the sound is off.")
        }
    }

    private func name(_ voice: VoiceChoice) -> Text {
        voice.language.isEmpty ? Text("Natural \(voice.name)") : Text(verbatim: "\(voice.name) (\(voice.language))")
    }

    @ViewBuilder private var natural: some View {
        LabeledContent {
            if let progress = model.progress {
                HStack(spacing: 10) {
                    ProgressView(value: progress).frame(width: 110)
                    Button("Cancel", action: model.cancelInstall)
                }
            } else if model.hasNaturalVoice {
                Button("Delete", role: .destructive, action: model.uninstall)
            } else {
                Button("Download (\(model.packSize.formatted(.byteCount(style: .file))))", action: model.install)
            }
        } label: {
            Text("Natural voice")
            Text("Supertonic 2, by Supertone. English, Spanish, French, Portuguese and Korean.")
            if let license = Self.license {
                Link("Its license forbids some uses, such as imitating someone to deceive.", destination: license).font(.callout)
            }
        }
        if let problem = model.problem { Text(verbatim: problem).foregroundStyle(Palette.ember) }
    }
}
