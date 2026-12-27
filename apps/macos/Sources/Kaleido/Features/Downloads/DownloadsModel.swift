import KaleidoCore
import KaleidoPorts
import Observation

/// What the browser is downloading. Exists only meanwhile.
@Observable
final class DownloadsModel {
    @ObservationIgnored private let core: KaleidoCore
    @ObservationIgnored private let presence: PresenceModel
    @ObservationIgnored private let source: any DownloadSource
    /// Oldest first.
    private(set) var items: [FileDownload] = []

    /// Follows `source` while the setting is on.
    init(core: KaleidoCore, presence: PresenceModel, source: any DownloadSource) {
        (self.core, self.presence, self.source) = (core, presence, source)
    }

    /// How much of everything is done, from 0 to 1. Nil when no size is known.
    var fraction: Double? {
        let known = items.compactMap(\.fraction)
        return known.isEmpty ? nil : known.reduce(0, +) / Double(known.count)
    }

    /// Looks again. Call about once per second.
    func tick() {
        source.isOn = presence.settings.showsDownloads
        let now = source.read()
        guard now != items else { return }
        if now.isEmpty != items.isEmpty { core.setDownloading(downloading: !now.isEmpty) }
        items = now
    }

    /// Stops a download.
    func cancel(_ item: FileDownload) { source.cancel(item.id) }
}
