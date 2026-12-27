import AppKit
import KaleidoCore
import KaleidoPorts

/// Reads the library of Apple Music and plays in both apps with their own scripting. Spotify offers no way to read its library.
public struct ScriptedMusicLibrary: MusicLibrary {
    private static let music = "com.apple.Music", spotify = "com.spotify.client"
    private static let mostSongs = 12

    /// Reads nothing until asked.
    public init() {}

    /// Music apps installed, the open one first.
    public func services() async -> [MusicService] {
        let installed = [(MusicService.spotify, Self.spotify), (.appleMusic, Self.music)].filter { Self.address(of: $0.1) != nil }
        return installed.filter { Self.isOpen($0.1) }.map(\.0) + installed.filter { !Self.isOpen($0.1) }.map(\.0)
    }

    /// Whether the library of Apple Music can be read. Unavailable while the app is closed. Never asks.
    public func access() async -> ArtworkAccess { Self.isOpen(Self.music) ? await OSAScript.access(to: Self.music) : .unavailable }

    /// Opens Apple Music out of sight and asks the user. Returns true when they agree.
    public func requestAccess() async -> Bool {
        guard await Self.launch(Self.music) else { return false }
        return await OSAScript.access(to: Self.music, asking: true) == .granted
    }

    /// The user's playlists.
    public func playlists() async -> [MusicItem] {
        await items(
            """
            repeat with aGroup in {user playlists whose special kind is none, subscription playlists}
                repeat with anItem in aGroup
                    set end of found to (persistent ID of anItem) & tab & (name of anItem)
                end repeat
            end repeat
            """, isPlaylist: true)
    }

    /// Songs of the library that fit a text, the best first.
    public func songs(matching text: String) async -> [MusicItem] {
        await items(
            """
            set matches to (search library playlist 1 for (item 1 of argv))
            repeat with anItem in matches
                if (count of found) is \(Self.mostSongs) then exit repeat
                set end of found to (persistent ID of anItem) & tab & (name of anItem) & tab & (artist of anItem)
            end repeat
            """, isPlaylist: false, text)
    }

    /// Picture of an item.
    public func cover(of item: MusicItem) async -> Data? {
        let song = item.isPlaylist ? "track 1 of \(Self.reference(to: item))" : Self.reference(to: item)
        guard let text = try? await run("return raw data of artwork 1 of \(song)", item.id) else { return nil }
        return ScriptedArtwork.decodeAppleScriptData(text)
    }

    /// Plays an item of the library.
    public func play(_ item: MusicItem) async throws { try await run("play \(Self.reference(to: item))", item.id) }

    /// Plays something from Spotify in its app.
    public func play(uri: String) async throws {
        guard let uri = spotifyUri(text: uri) else { throw PlayerError.failed }
        guard await Self.launch(Self.spotify) else { throw PlayerError.noPlayer }
        try await OSAScript.run([
            "-e", "on run argv", "-e", "tell application id \"\(Self.spotify)\" to play track (item 1 of argv)", "-e", "end run", uri,
        ])
    }

    /// Shows the results of a search inside an app.
    public func search(_ text: String, in service: MusicService) async throws {
        let words = text.addingPercentEncoding(withAllowedCharacters: .alphanumerics) ?? ""
        let address = service == .spotify ? "spotify:search:\(words)" : "music://music.apple.com/search?term=\(words)"
        guard let url = URL(string: address), NSWorkspace.shared.open(url) else { throw PlayerError.noPlayer }
    }

    /// Finds it by its name in the library, which travels as an argument and never as part of the script.
    private static func reference(to item: MusicItem) -> String {
        "(first \(item.isPlaylist ? "playlist" : "track of library playlist 1") whose persistent ID is (item 1 of argv))"
    }

    private func items(_ body: String, isPlaylist: Bool, _ arguments: String...) async -> [MusicItem] {
        guard await access() == .granted else { return [] }
        let script = "set found to {}\n\(body)\nset AppleScript's text item delimiters to linefeed\nreturn found as text"
        let text = (try? await run(script, arguments)) ?? ""
        return text.split(separator: "\n").compactMap { line in
            let parts = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            guard parts.count >= 2, !parts[0].isEmpty else { return nil }
            return MusicItem(id: parts[0], title: parts[1], artist: parts.count > 2 ? parts[2] : "", isPlaylist: isPlaylist)
        }
    }

    @discardableResult
    private func run(_ body: String, _ arguments: String...) async throws -> String { try await run(body, arguments) }

    private func run(_ body: String, _ arguments: [String]) async throws -> String {
        try await OSAScript.run(["-e", "on run argv\ntell application id \"\(Self.music)\"\n\(body)\nend tell\nend run"] + arguments)
    }

    private static func address(of app: String) -> URL? { NSWorkspace.shared.urlForApplication(withBundleIdentifier: app) }
    private static func isOpen(_ app: String) -> Bool { !NSRunningApplication.runningApplications(withBundleIdentifier: app).isEmpty }

    /// Opens an app out of sight and waits until it listens.
    private static func launch(_ app: String) async -> Bool {
        if isOpen(app) { return true }
        guard let url = address(of: app) else { return false }
        let quietly = NSWorkspace.OpenConfiguration()
        (quietly.activates, quietly.hides) = (false, true)
        guard let opened = try? await NSWorkspace.shared.openApplication(at: url, configuration: quietly) else { return false }
        for _ in 0..<40 where !opened.isFinishedLaunching { try? await Task.sleep(for: .milliseconds(250)) }
        // The player starts a moment after the app does.
        try? await Task.sleep(for: .seconds(2))
        return true
    }
}
