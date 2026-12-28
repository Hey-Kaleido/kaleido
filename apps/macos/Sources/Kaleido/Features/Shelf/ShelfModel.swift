import Foundation
import KaleidoCore
import Observation

/// Files the user left on the island for a moment. Only their place is remembered, never a copy.
@Observable
final class ShelfModel {
    /// The newest goes first.
    private(set) var files: [URL] = []
    /// True while something is being dragged over the island.
    var isTargeted = false { didSet { if isTargeted != oldValue, isTargeted { onDrag() } } }
    /// Where the dragged file is, measured from the center of the island.
    var reach: CGFloat = 0
    /// Opens the island so the files have where to land.
    @ObservationIgnored var onDrag: () -> Void = {}
    @ObservationIgnored private let keeper = ShelfKeeper()

    /// Keeps files. Returns false when there was none.
    @discardableResult
    func add(_ urls: [URL]) -> Bool {
        let new = urls.filter(\.isFileURL)
        keeper.add(new: new.map(\.path))
        sync()
        return !new.isEmpty
    }

    /// Drops files that were moved or erased meanwhile.
    func refresh() {
        keep { FileManager.default.fileExists(atPath: $0.path) }
    }

    /// Takes one file off the island. The file itself is not touched.
    func remove(_ file: URL) { keep { $0 != file } }

    /// Takes every file off the island.
    func clear() { keep { _ in false } }

    private func keep(_ isKept: (URL) -> Bool) {
        keeper.keep(present: files.filter(isKept).map(\.path))
        sync()
    }

    private func sync() {
        let next = keeper.files().map { URL(filePath: $0) }
        if next != files { files = next }
    }
}
