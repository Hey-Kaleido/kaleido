import SwiftUI

/// State of the floating window where the user talks.
@Observable
final class TalkModel {
    /// Moments of a request made by voice.
    enum Phase: Equatable {
        /// Nothing on screen.
        case hidden
        /// The microphone is on.
        case listening
        /// The words fly to the island.
        case sending
        /// Nothing was understood; says why.
        case problem(String)
    }

    /// How long the words take to reach the island.
    static let flight = Duration.milliseconds(660)
    /// Current moment.
    var phase = Phase.hidden
    /// Counts the flights; each change starts the animation.
    var flights = 0
    /// Words that are flying, kept while the assistant already works on them.
    var words = ""
}
