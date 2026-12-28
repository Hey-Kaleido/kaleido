import KaleidoCore
import SwiftUI

/// The town whose weather is shown. Without one, nothing is asked.
struct WeatherSettingsView: View {
    /// Feature state.
    let model: WeatherModel
    @State private var name = ""

    var body: some View {
        Section {
            if let town = model.town {
                LabeledContent("Your town") {
                    Text(verbatim: town.name)
                    Button("Remove") { model.town = nil }
                }
            } else {
                TextField("Your town", text: $name, prompt: Text("City and country")).onSubmit { Task { await model.find(name) } }
                result
            }
        } footer: {
            VStack(alignment: .leading, spacing: 4) {
                Text(
                    "Off until you write a town. Apple Maps finds it, and MET Norway tells its weather from a point rounded to about one kilometer. Your location is never read."
                )
                WeatherCredit()
            }
        }
        .onChange(of: model.town) { name = "" }
    }

    @ViewBuilder private var result: some View {
        switch model.search {
        case .idle: EmptyView()
        case .searching: ProgressView().controlSize(.small)
        case .missing: Text("No town has that name.").foregroundStyle(Palette.ember)
        case .failed: Text("Maps did not answer. Try again in a while.").foregroundStyle(Palette.ember)
        case .found(let towns):
            ForEach(towns, id: \.self) { town in
                LabeledContent {
                    Button("Choose") { model.town = town }
                } label: {
                    Text(verbatim: town.name)
                }
            }
        }
    }
}
