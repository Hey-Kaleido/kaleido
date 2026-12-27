import Foundation
import Observation

/// Files the user left on the island for a moment. Only their place is remembered, never a copy.
@Observable
final class ShelfModel {
    /// The newest goes first.
    private(set) var files: [URL] = []
    /// True while something is being dragged over the island.
    var isTargeted = false { didSet { if isTargeted != oldValue, isTargeted { onDrag() } } }
    /// Opens the island so the files have where to land.
    @ObservationIgnored var onDrag: () -> Void = {}
    private static let most = 12

    /// Keeps files. Returns false when there was none.
    @discardableResult
    func add(_ urls: [URL]) -> Bool {
        let new = urls.filter(\.isFileURL)
        files = Array((new + files.filter { !new.contains($0) }).prefix(Self.most))
        return !new.isEmpty
    }

    /// Drops files that were moved or erased meanwhile.
    func refresh() {
        let present = files.filter { FileManager.default.fileExists(atPath: $0.path) }
        if present != files { files = present }
    }

    /// Takes one file off the island. The file itself is not touched.
    func remove(_ file: URL) { files.removeAll { $0 == file } }

    /// Takes every file off the island.
    func clear() { files = [] }
}
