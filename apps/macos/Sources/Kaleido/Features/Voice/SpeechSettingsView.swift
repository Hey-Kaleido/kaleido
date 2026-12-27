import KaleidoCore
import SwiftUI

/// Chooses whether answers are said out loud, and how.
struct SpeechSettingsView: View {
    /// Feature state.
    @Bindable var model: SpeechModel
    private static let speeds: [(UInt8, LocalizedStringKey)] = [(80, "Slow"), (100, "Normal"), (120, "Fast")]

    var body: some View {
        Section {
            Toggle("Answer out loud when I ask by voice", isOn: $model.settings.enabled)
            if model.settings.enabled {
                Picker("Voice", selection: $model.settings.voice) {
                    Text("Automatic").tag("")
                    ForEach(model.voices, id: \.id) { voice in Text(verbatim: "\(voice.name) (\(voice.language))").tag(voice.id) }
                }
                Picker("Speed", selection: $model.settings.speed) { ForEach(Self.speeds, id: \.0) { Text($0.1).tag($0.0) } }
                    .pickerStyle(.segmented)
                Button(model.isSpeaking ? "Stop" : "Listen to a sample") { if !model.stop() { Task { await model.tryOut() } } }
            }
        } footer: {
            Text("Uses the voices of your Mac, without the internet. It stays silent in calls, during your events and when the sound is off.")
        }
    }
}
