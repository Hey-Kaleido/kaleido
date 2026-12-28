import KaleidoCore
import SwiftUI

/// Now on top and the next hours below, as in the medium widget of Weather.
struct WeatherView: View {
    /// Name on screen.
    let town: Town
    /// What is known.
    let report: WeatherReport

    var body: some View {
        VStack(spacing: 0) {
            HStack(alignment: .top) {
                VStack(alignment: .leading, spacing: 0) {
                    Text(verbatim: town.name).font(.callout.weight(.semibold))
                    Text(verbatim: report.now.celsius.degrees).font(.system(size: 36, weight: .medium)).contentTransition(.numericText())
                }
                Spacer(minLength: 12)
                VStack(alignment: .trailing, spacing: 2) {
                    SkySymbol(sky: report.now.sky, isNight: report.now.isNight).font(.title3)
                    Text(verbatim: report.now.sky.name).font(.callout.weight(.medium))
                    Text("H:\(report.day.high.degrees) L:\(report.day.low.degrees)").font(.callout.monospacedDigit()).foregroundStyle(.secondary)
                        .accessibilityLabel("Between \(report.day.low.degrees) and \(report.day.high.degrees) in the next 24 hours.")
                }
            }
            .lineLimit(1)
            Spacer(minLength: 8)
            HStack(spacing: 0) {
                ForEach(report.ahead, id: \.at) { step in
                    VStack(spacing: 4) {
                        Text(step.at.date, format: .dateTime.hour()).font(.caption).foregroundStyle(.secondary)
                        SkySymbol(sky: step.sky, isNight: step.isNight).font(.body).frame(height: 16)
                        Text(verbatim: step.celsius.degrees).font(.callout.weight(.medium)).monospacedDigit()
                    }
                    .lineLimit(1).frame(maxWidth: .infinity)
                    .accessibilityElement(children: .combine)
                }
            }
        }
        .animation(Motion.content, value: report)
    }
}

/// The sky in the colors of the brand: clouds are white, the sun is yellow and rain is blue.
struct SkySymbol: View {
    /// What to draw.
    let sky: Sky
    /// Whether the moon is out.
    let isNight: Bool

    var body: some View {
        Image(systemName: sky.symbol(isNight: isNight)).symbolRenderingMode(.palette).foregroundStyle(colors.0, colors.1)
            .accessibilityLabel(Text(verbatim: sky.name))
    }

    private var colors: (Color, Color) {
        switch sky {
        case .clear: isNight ? (.white, .white) : (Palette.sun, Palette.sun)
        case .partlyCloudy: (.white, isNight ? .white : Palette.sun)
        case .thunder: (.white, Palette.sun)
        case .lightRain, .rain, .heavyRain, .sleet: (.white, Palette.sky)
        case .cloudy, .fog, .snow: (.white, .white)
        }
    }
}

/// The weather under a request, with tomorrow and who measured it.
struct WeatherCard: View {
    /// Feature state.
    let model: WeatherModel

    var body: some View {
        if let town = model.town, let report = model.report {
            Card {
                WeatherView(town: town, report: report).frame(height: 126).padding(.vertical, 4)
                if let wet = report.wet { Label(wet.warning, systemImage: "umbrella.fill").frame(maxWidth: .infinity, alignment: .leading) }
                if let tomorrow = report.tomorrow {
                    HStack(spacing: 8) {
                        Text("Tomorrow")
                        Spacer(minLength: 8)
                        SkySymbol(sky: tomorrow.sky, isNight: false)
                        Text(verbatim: tomorrow.sky.name).foregroundStyle(.secondary)
                        Text("H:\(tomorrow.high.degrees) L:\(tomorrow.low.degrees)").monospacedDigit()
                    }
                }
                WeatherCredit().font(.caption).frame(maxWidth: .infinity, alignment: .leading)
            }
        }
    }
}

/// The same view on the desktop, or the way to choose a town.
struct WeatherWidget: View {
    /// Feature state.
    let model: WeatherModel
    /// Opens the settings where the town is.
    let choose: () -> Void

    var body: some View {
        if let town = model.town {
            if let report = model.report {
                WeatherView(town: town, report: report)
            } else {
                note(town.name) {
                    if model.hasFailed {
                        Text("The weather did not arrive. It will be asked for again in a while.")
                    } else {
                        ProgressView().controlSize(.small)
                    }
                }
            }
        } else {
            note(String(localized: "Weather")) {
                Button("Choose your town…", action: choose).buttonStyle(.bordered).buttonBorderShape(.capsule).foregroundStyle(.white)
            }
        }
    }

    private func note(_ title: String, @ViewBuilder _ content: () -> some View) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            Text(verbatim: title).font(.callout.weight(.semibold)).foregroundStyle(Palette.sky)
            content().font(.body).foregroundStyle(.secondary)
            Spacer(minLength: 0)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

/// Names the source and its license, as it asks.
struct WeatherCredit: View {
    var body: some View {
        Text("Data from [MET Norway](https://www.met.no/en), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), rounded by Kaleido.")
            .foregroundStyle(.secondary).tint(.secondary)
    }
}
