import Foundation
import KaleidoBoard
import KaleidoPorts
import WidgetKit

/// The widgets of macOS, fed through a file that only the user can read.
public struct SystemWidgets: WidgetShelf {
    private let file: BoardFile

    /// Writes the board to `file`.
    public init(file: BoardFile = .shared) { self.file = file }

    /// Replaces the file, then asks the system to draw these again.
    public func publish(_ board: WidgetBoard, drawing names: Set<WidgetName>) throws {
        try file.write(board)
        for name in names { WidgetCenter.shared.reloadTimelines(ofKind: name.rawValue) }
    }

    /// Deletes the file.
    public func clear() throws { try file.remove() }

    /// Asks the system.
    public func placed() async -> Set<WidgetName>? {
        await withCheckedContinuation { done in
            WidgetCenter.shared.getCurrentConfigurations { result in
                done.resume(returning: (try? result.get()).map { Set($0.compactMap { WidgetName(rawValue: $0.kind) }) })
            }
        }
    }

    /// Messages sent by the widgets of this Mac.
    public func requests() -> AsyncStream<WidgetRequest> {
        AsyncStream { stream in
            let center = DistributedNotificationCenter.default()
            let observers = WidgetRequest.allCases.map { request in
                Observer(token: center.addObserver(forName: .init(request.message), object: nil, queue: nil) { _ in stream.yield(request) })
            }
            stream.onTermination = { _ in for observer in observers { DistributedNotificationCenter.default().removeObserver(observer.token) } }
        }
    }

    // The token is only handed back to the center, which is thread-safe.
    private struct Observer: @unchecked Sendable { let token: any NSObjectProtocol }
}
