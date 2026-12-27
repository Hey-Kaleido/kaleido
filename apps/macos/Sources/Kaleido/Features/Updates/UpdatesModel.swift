import Foundation
import KaleidoCore
import KaleidoPorts
import Observation

/// New versions of Kaleido. Looks for them when asked, or once a day if the user wants; installs only after a click.
@Observable
final class UpdatesModel {
    /// Where an update is.
    enum Stage: Equatable {
        case idle, checking, current
        case available(AppUpdate)
        case installing(AppUpdate, Double)
        case installed(AppUpdate)
    }

    @ObservationIgnored private let presence: PresenceModel
    @ObservationIgnored private let updater: any AppUpdater
    @ObservationIgnored private var work: Task<Void, Never>?
    @ObservationIgnored private var lastLook: Date?
    /// Where the update is now.
    private(set) var stage = Stage.idle
    /// Why the last step failed.
    private(set) var problem: String?

    /// `updater` finds and installs versions.
    init(presence: PresenceModel, updater: any AppUpdater) {
        self.presence = presence
        self.updater = updater
    }

    /// The version that is running.
    var version: String { updater.version }

    /// A version that waits for the user.
    var waiting: AppUpdate? {
        switch stage {
        case .available(let update), .installing(let update, _), .installed(let update): update
        case .idle, .checking, .current: nil
        }
    }

    /// Whether to look once a day.
    var checksDaily: Bool {
        get { presence.settings.checksUpdates }
        set { presence.settings.checksUpdates = newValue }
    }

    /// Looks in silence when a day has passed and the user wants it. Call often.
    func tick(now: Date = .now) {
        guard checksDaily, waiting == nil, work == nil else { return }
        guard isLookDue(last: lastLook.map { Int64($0.timeIntervalSince1970) }, now: Int64(now.timeIntervalSince1970)) else { return }
        look(isSilent: true, now: now)
    }

    /// Looks for a newer version, unless one already waits.
    func check() {
        guard waiting == nil, work == nil else { return }
        look(isSilent: false, now: .now)
    }

    /// Downloads and installs the version that waits.
    func install() {
        guard case .available(let update) = stage, work == nil else { return }
        (stage, problem) = (.installing(update, 0), nil)
        work = Task { [weak self] in
            guard let self else { return }
            do {
                try await updater.install { [weak self] fraction in
                    if case .installing = self?.stage { self?.stage = .installing(update, fraction) }
                }
                stage = .installed(update)
            } catch {
                (stage, problem) = (.available(update), Self.explain(error))
            }
            work = nil
        }
    }

    /// Stops the download.
    func cancel() { work?.cancel() }

    /// Opens the new version.
    func relaunch() {
        do { try updater.relaunch() } catch { problem = String(localized: "Quit Kaleido and open it again to use the new version.") }
    }

    private func look(isSilent: Bool, now: Date) {
        lastLook = now
        if !isSilent { (stage, problem) = (.checking, nil) }
        work = Task { [weak self] in
            guard let self else { return }
            do {
                let update = try await updater.check()
                stage = update.map(Stage.available) ?? .current
            } catch {
                if !isSilent { (stage, problem) = (.idle, Self.explain(error)) }
            }
            work = nil
        }
    }

    private static func explain(_ error: any Error) -> String? {
        switch error as? AppUpdateError {
        case .cancelled: nil
        case .busy: String(localized: "GitHub asks to wait. Try again in an hour.")
        case .unreachable, nil: String(localized: "GitHub could not be reached. Check your connection and try again.")
        case .damaged: String(localized: "The download did not match what was published and signed, so nothing changed.")
        case .noRoom: String(localized: "There is not enough space to save the new version.")
        case .notMovable: String(localized: "Move Kaleido to the Applications folder, open it from there and try again.")
        case .ownBuild: String(localized: "This copy was built from source. Build the new version, or download it from the releases page.")
        case .notAllowed:
            String(localized: "macOS did not let Kaleido replace itself. Allow it in System Settings, Privacy & Security, App Management.")
        }
    }
}
