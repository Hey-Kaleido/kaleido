import Foundation
import KaleidoCore
import Observation

/// The words of the song that plays. Nothing is looked up until the user says yes.
@Observable
final class LyricsModel {
    /// Finds the words of a song on the internet.
    typealias Search = @Sendable (NowPlaying) async throws -> Lyrics?

    /// What is known about the current song.
    enum State: Equatable {
        /// Not looked up yet.
        case idle
        /// Asking.
        case searching
        /// Here they are.
        case found(Lyrics)
        /// Nobody has written them down.
        case missing
        /// The service did not answer.
        case failed
    }

    @ObservationIgnored private let presence: PresenceModel
    @ObservationIgnored private let search: Search
    @ObservationIgnored private var media: NowPlaying?
    @ObservationIgnored private var known: [String: State] = [:]
    @ObservationIgnored private var waitUntil = Date.distantPast
    /// What is known about the current song.
    private(set) var state = State.idle
    /// Whether what plays is a song, not a web page.
    private(set) var canSearch = false
    /// Whether the words are on screen.
    var isOpen = false
    private static let mostKnown = 40
    private static let pause: TimeInterval = 30

    /// Uses `search` only while the setting is on.
    init(presence: PresenceModel, search: @escaping Search) {
        self.presence = presence
        self.search = search
    }

    /// Whether the user agreed to look songs up.
    var isAllowed: Bool {
        get { presence.settings.showsLyrics }
        set {
            presence.settings.showsLyrics = newValue
            if !newValue { (state, known) = (.idle, [:]) }
        }
    }

    /// Follows the player. A song is looked up only while its words are on screen.
    func follow(_ next: NowPlaying?) {
        if key(next) != key(media) {
            state = key(next).flatMap { known[$0] } ?? .idle
        }
        let isSong = next.map(hasLyricsQuery(media:)) ?? false
        if isSong != canSearch { canSearch = isSong }
        media = next
        guard isOpen, isAllowed, canSearch, state == .idle, .now >= waitUntil, let next else { return }
        state = .searching
        Task { await look(up: next) }
    }

    /// Asks again after a failure, once the service has had some rest.
    func retry() { if state == .failed { state = .idle } }

    /// Line being sung.
    func line(at position: TimeInterval) -> Int? {
        guard case .found(let lyrics) = state else { return nil }
        return lyricLine(lyrics: lyrics, position: position).map(Int.init)
    }

    private func look(up song: NowPlaying) async {
        let result: State
        do { result = try await search(song).map(State.found) ?? .missing } catch {
            waitUntil = .now + Self.pause
            result = .failed
        }
        // The user may have said no meanwhile.
        guard isAllowed else { return }
        if result != .failed, let key = key(song) {
            if known.count >= Self.mostKnown { known = [:] }
            known[key] = result
        }
        if key(song) == key(media) { state = result }
    }

    private func key(_ media: NowPlaying?) -> String? { media.map { "\($0.reading.artist)\n\($0.reading.title)" } }
}
