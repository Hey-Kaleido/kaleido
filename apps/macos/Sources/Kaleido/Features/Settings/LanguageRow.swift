import KaleidoCore
import KaleidoInfrastructure
import SwiftUI

/// Chooses the language of the app among the ones it comes with.
struct LanguageRow: View {
    @State private var choice = AppLanguagePreference.current
    @State private var opened = AppLanguagePreference.current
    private static let languages = appLanguages()
    private static let help = URL(string: "https://github.com/Hey-Kaleido/kaleido/issues")

    /// Names of the languages a request can be written in, in the current one.
    static var names: String {
        languages.filter(\.hasCommands).compactMap { Locale.current.localizedString(forIdentifier: $0.code) }.formatted(.list(type: .and))
    }

    var body: some View {
        Picker("Language", selection: $choice) {
            Text("The one of this Mac").tag("")
            ForEach(Self.languages, id: \.code) { Text(verbatim: $0.name).tag($0.code) }
        }
        .onChange(of: choice) { AppLanguagePreference.choose(choice) }
        if choice != opened {
            LabeledContent("The change shows when Kaleido opens again.") { Button("Reopen", action: AppLanguagePreference.reopen) }
        }
        if shown?.hasCommands == false {
            Text("Only the interface is translated. Write your requests in \(Self.names).").foregroundStyle(.secondary)
        }
        if shown?.isDraft == true, let help = Self.help {
            LabeledContent("Nobody who speaks this language has reviewed it yet.") { Link("Suggest a correction", destination: help) }
        }
    }

    private var shown: AppLanguage? {
        let code = choice.isEmpty ? AppLanguagePreference.shown : choice
        return Self.languages.first { $0.code == code }
    }
}
