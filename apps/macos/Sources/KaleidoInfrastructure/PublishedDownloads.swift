import Foundation
import KaleidoCore
import KaleidoPorts
import Synchronization

/// Downloads that apps such as Safari and Chrome publish to macOS for a folder. No extension and no reading of files.
@MainActor
public final class PublishedDownloads: DownloadSource {
    /// Progress arrives and leaves on threads macOS chooses.
    private final class Board: Sendable {
        struct Entry: @unchecked Sendable {
            let id = UUID()
            let progress: Progress
        }
        private let entries = Mutex<[Entry]>([])

        var all: [Entry] { entries.withLock { $0 } }
        func add(_ entry: Entry) { entries.withLock { $0.append(entry) } }
        func remove(_ id: UUID) { entries.withLock { $0.removeAll { $0.id == id } } }
        func clear() { entries.withLock { $0 = [] } }
    }

    private let folder: URL
    private let board = Board()
    private var subscription: Any?

    /// Follows what is saved in `folder`.
    public init(folder: URL = .downloadsDirectory) { self.folder = folder }

    /// Whether to follow them.
    public var isOn: Bool {
        get { subscription != nil }
        set {
            guard newValue != isOn else { return }
            if newValue {
                subscription = Progress.addSubscriber(forFileURL: folder, withPublishingHandler: Self.handler(board))
            } else {
                subscription.map(Progress.removeSubscriber)
                subscription = nil
                board.clear()
            }
        }
    }

    /// The ones under way, oldest first.
    public func read() -> [FileDownload] {
        board.all.compactMap { entry in
            let progress = entry.progress, details = progress.userInfo
            guard details[.fileOperationKindKey] as? String == Progress.FileOperationKind.downloading.rawValue, !progress.isFinished
            else { return nil }
            let file = (details[.fileURLKey] as? URL)?.lastPathComponent ?? ""
            return FileDownload(
                id: entry.id, name: downloadName(file: file) ?? "",
                fraction: progress.isIndeterminate ? nil : progress.fractionCompleted,
                secondsLeft: (details[.estimatedTimeRemainingKey] as? NSNumber)?.doubleValue, isCancellable: progress.isCancellable)
        }
    }

    /// Asks the app that downloads it to stop.
    public func cancel(_ id: FileDownload.ID) { board.all.first { $0.id == id }?.progress.cancel() }

    nonisolated private static func handler(_ board: Board) -> Progress.PublishingHandler {
        { progress in
            let entry = Board.Entry(progress: progress)
            board.add(entry)
            return { board.remove(entry.id) }
        }
    }
}
