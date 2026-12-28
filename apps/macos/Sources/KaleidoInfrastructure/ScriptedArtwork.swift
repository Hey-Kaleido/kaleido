import AppKit
import KaleidoCore
import KaleidoPorts

/// Asks the app that plays for its picture. The system knows it too, but does not hand it to other apps.
public struct ScriptedArtwork: ArtworkSource {
    private enum Origin {
        case spotify, music
        /// Browsers differ only in how they call the name of a tab.
        case browser(tabName: String)

        init?(_ app: String) {
            switch app {
            case "com.spotify.client": self = .spotify
            case "com.apple.Music": self = .music
            case "com.apple.Safari": self = .browser(tabName: "name")
            case "com.google.Chrome", "com.brave.Browser", "com.microsoft.edgemac", "com.vivaldi.Vivaldi": self = .browser(tabName: "title")
            default: return nil
            }
        }
    }

    /// Reads nothing until asked.
    public init() {}

    /// Whether the app that plays lets Kaleido read it. Never asks.
    public func access(to app: String) async -> ArtworkAccess { Origin(app) == nil ? .unavailable : await OSAScript.access(to: app) }

    /// Asks the user. Returns true when they agree.
    public func requestAccess(to app: String) async -> Bool { await OSAScript.access(to: app, asking: true) == .granted }

    /// The picture, only with permission.
    public func artwork(for media: MediaReading) async -> Data? {
        guard let origin = Origin(media.appId), await access(to: media.appId) == .granted else { return nil }
        let target = "tell application id \"\(media.appId)\" to get "
        switch origin {
        case .spotify: return await download(try? await OSAScript.run(["-e", target + "artwork url of current track"]))
        case .music:
            guard let text = try? await OSAScript.run(["-e", target + "raw data of artwork 1 of current track"]) else { return nil }
            return Self.decodeAppleScriptData(text)
        case .browser(let tabName):
            // The title travels as an argument: a page chooses it, so it must never be part of the script.
            let address = try? await OSAScript.run(["-e", Self.search(media.appId, tabName), media.title])
            return await download(address.flatMap { videoThumbnail(address: $0) })
        }
    }

    /// Finds the video's own tab. The address of any other tab never leaves the browser.
    private static func search(_ app: String, _ tabName: String) -> String {
        """
        on run argv
            tell application id "\(app)"
                repeat with aWindow in windows
                    set found to (URL of tabs of aWindow whose \(tabName) contains (item 1 of argv) and URL contains "youtu")
                    if (count of found) > 0 then return item 1 of found
                end repeat
            end tell
            return ""
        end run
        """
    }

    private func download(_ address: String?) async -> Data? {
        guard let url = address.flatMap(URL.init(string:)), url.scheme == "https" else { return nil }
        guard let (data, response) = try? await URLSession.shared.data(from: url) else { return nil }
        return (response as? HTTPURLResponse)?.statusCode == 200 ? data : nil
    }

    /// AppleScript prints binary values as «data TYPEhex…».
    static func decodeAppleScriptData(_ text: String) -> Data? {
        guard text.hasPrefix("«data "), text.hasSuffix("»") else { return nil }
        let hex = Array(text.dropFirst(10).dropLast().utf8)
        guard hex.count.isMultiple(of: 2), !hex.isEmpty else { return nil }
        var data = Data(capacity: hex.count / 2)
        for index in stride(from: 0, to: hex.count, by: 2) {
            guard let high = Character(UnicodeScalar(hex[index])).hexDigitValue, let low = Character(UnicodeScalar(hex[index + 1])).hexDigitValue
            else { return nil }
            data.append(UInt8(high << 4 | low))
        }
        return data
    }
}
