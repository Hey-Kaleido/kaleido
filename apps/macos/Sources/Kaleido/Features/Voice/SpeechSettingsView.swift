import KaleidoCore
import KaleidoPorts
import SwiftUI

/// Chooses whether answers are said out loud, and how.
struct SpeechSettingsView: View {
    /// Feature state.
    @Bindable var model: SpeechModel
    private static let speeds: [(UInt8, LocalizedStringKey)] = [(80, "Slow"), (100, "Normal"), (120, "Fast")]

    var body: some View {
        Section {
            Toggle(isOn: $model.settings.enabled) {
                Hinted(
                    "Answer out loud when I ask by voice",
                    hint: "Speaks on your Mac, without the internet. It stays silent in calls, during your events and when the sound is off.")
            }
            if model.settings.enabled {
                Picker("Voice", selection: $model.settings.voice) {
                    Text("Automatic").tag("")
                    ForEach(model.voices, id: \.id) { voice in name(voice).tag(voice.id) }
                }
                ForEach(model.packs) { row($0) }
                if let problem = model.problem { Text(verbatim: problem).foregroundStyle(Palette.ember) }
                Picker("Speed", selection: $model.settings.speed) { ForEach(Self.speeds, id: \.0) { Text($0.1).tag($0.0) } }
                    .pickerStyle(.segmented)
                Button(model.isSpeaking ? "Stop" : "Listen to a sample") { if !model.stop() { Task { await model.tryOut() } } }
            }
        }
    }

    private func name(_ voice: VoiceChoice) -> Text {
        Text(verbatim: voice.language.isEmpty ? voice.name : "\(voice.name) (\(voice.language))")
    }

    private func row(_ pack: VoicePack) -> some View {
        LabeledContent {
            if let progress = model.progress, progress.id == pack.id {
                HStack(spacing: 10) {
                    ProgressView(value: progress.fraction).frame(width: 110)
                    Button("Cancel", action: model.cancelInstall)
                }
            } else if pack.isInstalled {
                Button("Delete", role: .destructive) { model.uninstall(pack.id) }
            } else {
                Button("Download (\(pack.size.formatted(.byteCount(style: .file))))") { model.install(pack.id) }.disabled(model.progress != nil)
            }
        } label: {
            Text("Natural voice")
            Text("\(pack.name), by \(pack.author): \(languages(of: pack)).")
            if pack.isLarge { Text("More expressive. It uses about 4 GB of memory while it speaks, and takes a moment to start.") }
            if let license = pack.license {
                Link(pack.isLarge ? "License" : "Its license forbids some uses, such as imitating someone to deceive.", destination: license).font(
                    .callout)
            }
        }
    }

    private func languages(of pack: VoicePack) -> String {
        pack.languages.compactMap { Locale.current.localizedString(forLanguageCode: $0) }.formatted(.list(type: .and))
    }
}
