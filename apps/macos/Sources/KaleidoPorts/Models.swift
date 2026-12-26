import Foundation
import KaleidoCore

extension Meeting: Identifiable {}
extension Todo: Identifiable {}

extension Timestamp {
    /// The same instant as a Foundation date.
    public var date: Date { Date(timeIntervalSince1970: TimeInterval(self)) }
}

extension Date {
    /// The same instant for the core, to the second.
    public var timestamp: Timestamp { Timestamp(timeIntervalSince1970) }
}

extension MediaReading {
    /// The same media with a new state, measured now.
    public func with(isPlaying: Bool, position: TimeInterval) -> MediaReading {
        var copy = self
        copy.isPlaying = isPlaying
        copy.position = position
        copy.measuredAt = Date.now.timeIntervalSince1970
        return copy
    }
}
