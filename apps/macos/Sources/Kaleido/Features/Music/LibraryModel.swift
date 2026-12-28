import AppKit
import KaleidoCore
import KaleidoPorts
import Observation

/// Something that can be played with one click.
enum Playable: Identifiable, Hashable {
    /// Kept from a Spotify link.
    case saved(SavedMusic)
    /// From the library of Apple Music.
    case library(MusicItem)

    /// Unique among both.
    var id: String {
        switch self {
        case .saved(let music): music.uri
        case .library(let item): item.id
        }
    }

    /// Its title.
    var title: String {
        switch self {
        case .saved(let music): music.title
        case .library(let item): item.title
        }
    }
}

/// How a request for music by name ended.
enum PlayResult {
    /// It plays.
    case playing
    /// Nothing at hand has that name, so an app shows its results.
    case searching(app: String)
    /// Why it could not.
    case failed(String)
}

/// Music by name: what the user keeps at hand, their playlists and a search.
@Observable
final class LibraryModel {
    /// Finds the title and the picture of a Spotify name.
    typealias LookUp = @Sendable (String) async throws -> SavedMusic

    @ObservationIgnored private let presence: PresenceModel
    @ObservationIgnored private let library: any MusicLibrary
    @ObservationIgnored private let lookUp: LookUp
    @ObservationIgnored private var search: Task<Void, Never>?
    @ObservationIgnored private var covers: [String: NSImage] = [:]
    /// Whether the panel is on screen.
    var isOpen = false
    /// What the user types. A Spotify link is kept at once.
    var query = "" { didSet { if query != oldValue { edited() } } }
    /// Links whose title is on its way.
    private(set) var arriving = 0
    /// The user's playlists.
    private(set) var playlists: [MusicItem] = []
    /// Songs that fit what the user typed.
    private(set) var songs: [MusicItem] = []
    /// Whether the library of Apple Music can be read.
    private(set) var access = ArtworkAccess.unavailable
    /// Music apps installed, the open one first.
    private(set) var services: [MusicService] = []
    /// Why the last action failed.
    private(set) var problem: String?

    /// Uses `lookUp` only for links that the user pastes.
    init(presence: PresenceModel, library: any MusicLibrary, lookUp: @escaping LookUp = lookUpMusic(uri:)) {
        (self.presence, self.library, self.lookUp) = (presence, library, lookUp)
    }

    /// What the user keeps at hand.
    var saved: [SavedMusic] { presence.settings.savedMusic }

    /// Everything at hand, or what fits the text.
    var items: [Playable] {
        let all = saved.map(Playable.saved) + playlists.map(Playable.library)
        let fitting = matchingTitles(text: words, titles: all.map(\.title)).map { all[Int($0)] }
        return words.isEmpty ? fitting : fitting + songs.map(Playable.library)
    }

    /// The text without the spaces around it.
    var words: String { query.trimmingCharacters(in: .whitespaces) }

    /// Reads the apps and the playlists again. Never asks for a permission.
    func reload() async {
        (services, access) = (await library.services(), await library.access())
        if access == .granted { playlists = await library.playlists() }
    }

    /// Lets Kaleido read the library: asks the user, or opens System Settings if they said no before.
    func allow() async {
        if access == .denied { return SystemSettings.open(.automation) }
        _ = await SystemPrompt.during { await library.requestAccess() }
        await reload()
    }

    /// Plays one item. Returns false and sets `problem` when it fails.
    @discardableResult
    func play(_ item: Playable) async -> Bool {
        await attempt {
            switch item {
            case .saved(let music): try await library.play(uri: music.uri)
            case .library(let item): try await library.play(item)
            }
        }
    }

    /// Plays the first result, or looks for the text in the first app.
    func playFirst() async {
        guard !words.isEmpty else { return }
        await search?.value
        if let first = items.first { await play(first) } else if let service = services.first { await search(in: service) }
    }

    /// Shows the results for the text inside an app.
    func search(in service: MusicService) async {
        let words = words
        await attempt { try await library.search(words, in: service) }
    }

    /// Plays what the user named: what they keep first, then their library. Otherwise an app shows its results.
    func play(named name: String, on service: MusicService?) async -> PlayResult {
        await reload()
        if service == .appleMusic, access != .granted { await allow() }
        if let item = await find(name, on: service) { return await play(item) ? .playing : .failed(problem ?? "") }
        guard let target = service ?? services.first else { return .failed(String(localized: "Open a player first.")) }
        let isShown = await attempt { try await library.search(name, in: target) }
        return isShown ? .searching(app: Self.name(of: target)) : .failed(problem ?? "")
    }

    /// Forgets a link.
    func remove(_ music: SavedMusic) { presence.settings.savedMusic.removeAll { $0.uri == music.uri } }

    /// Picture of a library item, read once.
    func cover(of item: MusicItem) async -> NSImage? {
        if let known = covers[item.id] { return known }
        let image = await library.cover(of: item).flatMap(NSImage.init(data:))
        covers[item.id] = image
        return image
    }

    /// How people call an app.
    static func name(of service: MusicService) -> String {
        switch service {
        case .spotify: "Spotify"
        case .appleMusic: "Apple Music"
        }
    }

    private func find(_ name: String, on service: MusicService?) async -> Playable? {
        for place in musicPlaces(service: service) {
            switch place {
            case .saved: if let index = pickTitle(wanted: name, titles: saved.map(\.title)) { return .saved(saved[Int(index)]) }
            case .playlists: if let index = pickTitle(wanted: name, titles: playlists.map(\.title)) { return .library(playlists[Int(index)]) }
            case .songs: if let song = await library.songs(matching: name).first { return .library(song) }
            }
        }
        return nil
    }

    private func edited() {
        search?.cancel()
        problem = nil
        if let uri = spotifyUri(text: query) {
            query = ""
            arriving += 1
            Task { await keep(uri) }
            return
        }
        let words = words
        guard !words.isEmpty else {
            songs = []
            return
        }
        search = Task {
            // Waits for a pause in the typing.
            try? await Task.sleep(for: .milliseconds(250))
            guard !Task.isCancelled else { return }
            let found = await library.songs(matching: words)
            if !Task.isCancelled { songs = found }
        }
    }

    private func keep(_ uri: String) async {
        defer { arriving -= 1 }
        do {
            let music = try await lookUp(uri)
            presence.settings.savedMusic = keepMusic(music: music, saved: saved)
        } catch MusicLookupFailure.Missing {
            problem = String(localized: "Spotify does not show that link to everyone. Make it public and try again.")
        } catch {
            problem = String(localized: "Spotify did not answer. Try again in a moment.")
        }
    }

    @discardableResult
    private func attempt(_ action: () async throws -> Void) async -> Bool {
        do {
            try await SystemPrompt.during { try await action() }
            problem = nil
            return true
        } catch PlayerError.notAllowed {
            problem = String(localized: "Allow music control in Settings, Privacy, Automation.")
        } catch PlayerError.noPlayer {
            problem = String(localized: "Open a player first.")
        } catch {
            problem = String(localized: "The player did not respond.")
        }
        return false
    }
}
