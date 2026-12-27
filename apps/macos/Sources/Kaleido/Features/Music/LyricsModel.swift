import Foundation
import KaleidoCore
import Observation

/// The words of the song that plays. Nothing is looked up until the user says yes.
@Observable
final class LyricsModel {
    /// Finds the words of a song on the internet.
    typealias Search = @Sendable (NowPlaying) async throws -> Lyrics?

    @ObservationIgnored private let presence: PresenceModel
    @ObservationIgnored private let search: Search
    @ObservationIgnored private let keeper = LyricsKeeper()
    /// What is known about the current song.
    private(set) var state = LyricsState.idle
    /// Whether what plays is a song, not a web page.
    private(set) var canSearch = false
    /// Whether the words are on screen.
    var isOpen = false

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
            if !newValue { keeper.forget() }
            sync()
        }
    }

    /// Follows the player. A song is looked up only while its words are on screen.
    func follow(_ next: NowPlaying?) {
        let isSong = next.map(hasLyricsQuery(media:)) ?? false
        if isSong != canSearch { canSearch = isSong }
        let isDue = keeper.follow(media: next, isWanted: isOpen && isAllowed)
        sync()
        if isDue, let next { Task { await look(up: next) } }
    }

    /// Asks again after a failure, once the service has had some rest.
    func retry() {
        keeper.retry()
        sync()
    }

    /// Line being sung.
    func line(at position: TimeInterval) -> Int? {
        guard case .found(let lyrics) = state else { return nil }
        return lyricLine(lyrics: lyrics, position: position).map(Int.init)
    }

    private func look(up song: NowPlaying) async {
        let result: LyricsState
        do { result = try await search(song).map(LyricsState.found) ?? .missing } catch { result = .failed }
        // The user may have said no meanwhile.
        guard isAllowed else { return }
        keeper.found(media: song, state: result)
        sync()
    }

    private func sync() {
        let next = keeper.state()
        if next != state { state = next }
    }
}
