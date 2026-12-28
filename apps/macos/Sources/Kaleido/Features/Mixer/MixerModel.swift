import Foundation
import KaleidoCore
import KaleidoPorts
import Observation

/// Volume of each app and the output in use. Everything returns to normal when Kaleido quits.
@Observable
final class MixerModel {
    @ObservationIgnored private let mixer: any SoundMixer
    @ObservationIgnored private let keeper = VolumeKeeper()
    /// Apps making sound, plus those with a changed volume.
    private(set) var apps: [SoundingApp] = []
    /// Places where sound can come out.
    private(set) var outputs: [SoundOutput] = []
    /// The one in use.
    private(set) var output: String?
    /// Volumes the user changed, from 0 to 100.
    private(set) var volumes: [String: UInt8] = [:]
    /// What went wrong, if anything.
    private(set) var problem: String?
    /// Whether the controls are on screen.
    var isOpen = false {
        didSet {
            if isOpen { reload() }
            problem = nil
        }
    }

    /// Reads nothing until opened or asked.
    init(mixer: any SoundMixer) { self.mixer = mixer }

    /// Volume of an app, from 0 to 100.
    func volume(of app: SoundingApp) -> UInt8 { volumes[app.id] ?? 100 }

    /// Follows apps that open and close. Call about once per second.
    func tick() {
        if !volumes.isEmpty { mixer.refresh() }
        if isOpen { reload() }
    }

    /// Plays through another output.
    func use(_ output: SoundOutput) {
        do { try mixer.use(output: output.id) } catch { problem = String(localized: "macOS could not do that.") }
        reload()
    }

    /// Changes the volume of an app. While one change is being made only the last one waits.
    func set(_ percent: UInt8, for app: SoundingApp) async {
        problem = nil
        let isFree = keeper.set(app: app.id, percent: percent)
        volumes = keeper.volumes()
        guard isFree else { return }
        var next: UInt8? = percent
        while let percent = next {
            do { try await mixer.set(volume: Double(percent) / 100, for: app.id) } catch {
                keeper.failed(app: app.id)
                volumes = keeper.volumes()
                problem = Self.explain(error, app)
                return
            }
            next = keeper.made(app: app.id, percent: percent)
        }
    }

    /// Changes the volume of the app the user named. Returns what went wrong, if anything.
    func act(on name: String, _ change: VolumeChange) async -> String? {
        reload()
        guard case .app(let index) = matchApp(wanted: name, role: nil, apps: apps.map { [$0.name] }) else {
            return String(localized: "“\(name)” is not making sound now.")
        }
        let app = apps[Int(index)]
        await set(changedVolume(change: change, current: volume(of: app)), for: app)
        return problem
    }

    private func reload() {
        let playing = mixer.apps, silent = keeper.silent(playing: playing.map(\.id), known: apps.map(\.id))
        let kept = apps.filter { silent.contains($0.id) }
        let next = (playing + kept).sorted { $0.name.localizedStandardCompare($1.name) == .orderedAscending }
        if next != apps { apps = next }
        let places = mixer.outputs, current = mixer.output
        if places != outputs { outputs = places }
        if current != output { output = current }
    }

    private static func explain(_ error: any Error, _ app: SoundingApp) -> String {
        guard error as? MixerError == .nothingHeard else { return String(localized: "macOS could not do that.") }
        return String(
            localized:
                "No sound arrived from \(app.name). Play something in it, and allow Kaleido in System Settings, Privacy & Security, Screen & System Audio Recording."
        )
    }
}
