import Foundation
import KaleidoCore
import KaleidoPorts
import Observation

/// The weather of the user's town. Nothing is asked until they say which one.
@Observable
final class WeatherModel {
    /// Asks a service, with the town and the mark of its last answer.
    typealias Read = @Sendable (Town, String?) async -> WeatherNews

    /// How a search for a town ended.
    enum Search: Equatable {
        case idle, searching, missing, failed
        /// Several towns have that name.
        case found([Town])
    }

    @ObservationIgnored private let presence: PresenceModel
    @ObservationIgnored private let read: Read
    @ObservationIgnored private let finder: any TownFinder
    @ObservationIgnored private let keeper = WeatherKeeper()
    @ObservationIgnored private var question: Task<Void, Never>?
    /// What is known now; nil while nothing is.
    private(set) var report: WeatherReport?
    /// Whether the last question failed.
    private(set) var hasFailed = false
    /// The town being looked for.
    private(set) var search = Search.idle

    /// Shares the settings with the other features.
    init(presence: PresenceModel, finder: any TownFinder, read: @escaping Read) {
        self.presence = presence
        self.finder = finder
        self.read = read
    }

    /// Where the user wants to know the weather; nil turns it off.
    var town: Town? {
        get { presence.settings.town }
        set {
            presence.settings.town = newValue
            search = .idle
            tick()
        }
    }

    /// Keeps the widget up to date. Call about once per second; the service is asked only when it may have news.
    func tick() { follow(isWanted: presence.settings.widgets.contains { $0.kind == .weather }) }

    /// The weather in words, asked for if it is not known; nil when it did not arrive.
    func tell() async -> String? {
        follow(isWanted: true)
        await question?.value
        guard let town, let report else { return nil }
        return report.summary(of: town)
    }

    /// Looks for a town and uses it when only one has that name.
    func find(_ name: String) async {
        let name = name.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !name.isEmpty, search != .searching else { return }
        search = .searching
        do {
            let towns = try await finder.towns(named: name)
            if towns.count == 1 { town = towns[0] } else { search = towns.isEmpty ? .missing : .found(towns) }
        } catch { search = .failed }
    }

    private func follow(isWanted: Bool) {
        if keeper.follow(town: town, isWanted: isWanted), let town {
            question = Task {
                keeper.take(town: town, news: await read(town, keeper.stamp()))
                sync()
            }
        }
        sync()
    }

    private func sync() {
        let next = keeper.report(), failed = keeper.hasFailed()
        if next != report { report = next }
        if failed != hasFailed { hasFailed = failed }
    }
}

extension WeatherReport {
    /// What matters now, as sentences that sound well out loud.
    func summary(of town: Town) -> String {
        var parts = [
            String(localized: "\(town.name): \(now.celsius.degrees). \(now.sky.name)."),
            String(localized: "Between \(day.low.degrees) and \(day.high.degrees) in the next 24 hours."),
        ]
        if let wet { parts.append(wet.warning) }
        if let tomorrow {
            parts.append(String(localized: "Tomorrow: \(tomorrow.sky.name), from \(tomorrow.low.degrees) to \(tomorrow.high.degrees)."))
        }
        return parts.joined(separator: " ")
    }
}

extension WeatherStep {
    /// Says when it will stop being dry.
    var warning: String { String(localized: "From \(at.date.formatted(.dateTime.hour())): \(sky.name).") }
}

extension Double {
    /// Degrees Celsius in the unit of the user, such as "18°".
    var degrees: String {
        let unit = UnitTemperature(forLocale: .autoupdatingCurrent)
        // Adding zero turns -0 into 0.
        let value = Measurement(value: self, unit: UnitTemperature.celsius).converted(to: unit).value.rounded() + 0
        return Measurement(value: value, unit: unit)
            .formatted(
                .measurement(width: .narrow, usage: .asProvided, hidesScaleName: true, numberFormatStyle: .number.precision(.fractionLength(0))))
    }
}

extension Sky {
    /// Name on screen.
    var name: String {
        switch self {
        case .clear: String(localized: "Clear sky")
        case .partlyCloudy: String(localized: "Partly cloudy")
        case .cloudy: String(localized: "Cloudy")
        case .fog: String(localized: "Fog")
        case .lightRain: String(localized: "Light rain")
        case .rain: String(localized: "Rain")
        case .heavyRain: String(localized: "Heavy rain")
        case .sleet: String(localized: "Sleet")
        case .snow: String(localized: "Snow")
        case .thunder: String(localized: "Thunderstorm")
        }
    }

    /// SF Symbol, with the moon at night.
    func symbol(isNight: Bool) -> String {
        switch self {
        case .clear: isNight ? "moon.stars.fill" : "sun.max.fill"
        case .partlyCloudy: isNight ? "cloud.moon.fill" : "cloud.sun.fill"
        case .cloudy: "cloud.fill"
        case .fog: "cloud.fog.fill"
        case .lightRain: "cloud.drizzle.fill"
        case .rain: "cloud.rain.fill"
        case .heavyRain: "cloud.heavyrain.fill"
        case .sleet: "cloud.sleet.fill"
        case .snow: "cloud.snow.fill"
        case .thunder: "cloud.bolt.rain.fill"
        }
    }
}
