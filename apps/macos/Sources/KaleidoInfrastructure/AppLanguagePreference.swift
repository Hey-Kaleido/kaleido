import AppKit
import KaleidoCore

/// The language macOS uses for this app alone, the same one as in Language & Region.
@MainActor
public enum AppLanguagePreference {
    private static let key = "AppleLanguages"

    /// Code of one of the languages of the app; empty follows the Mac.
    public static var current: String {
        let own = Bundle.main.bundleIdentifier.flatMap { UserDefaults.standard.persistentDomain(forName: $0)?[key] as? [String] }
        return own?.first.map(code) ?? ""
    }

    /// Code of the language on screen now.
    public static var shown: String { code(Bundle.main.preferredLocalizations.first ?? "en") }

    /// Changes it for the next time the app opens. The other languages of the Mac stay, so they can still be spoken.
    public static func choose(_ code: String) {
        guard !code.isEmpty else { return UserDefaults.standard.removeObject(forKey: key) }
        let global = CFPreferencesCopyValue(key as CFString, kCFPreferencesAnyApplication, kCFPreferencesCurrentUser, kCFPreferencesAnyHost)
        UserDefaults.standard.set(order(global as? [String] ?? [], first: code), forKey: key)
    }

    /// Opens the app again.
    public static func reopen() {
        let configuration = NSWorkspace.OpenConfiguration()
        configuration.createsNewApplicationInstance = true
        NSWorkspace.shared.openApplication(at: Bundle.main.bundleURL, configuration: configuration) { app, _ in
            guard app != nil else { return }
            Task { @MainActor in NSApp.terminate(nil) }
        }
    }

    /// Puts a language first and keeps the user's own region of it.
    nonisolated static func order(_ languages: [String], first chosen: String) -> [String] {
        let own = languages.filter { code($0) == chosen }
        return (own.isEmpty ? [chosen] : own) + languages.filter { code($0) != chosen }
    }

    nonisolated private static func code(_ language: String) -> String {
        let plain = language.replacing("_", with: "-")
        // "zh-Hans-SG" is "zh-Hans", and "es-MX" is "es".
        return appLanguages().map(\.code).first { plain == $0 || plain.hasPrefix($0 + "-") } ?? String(plain.prefix { $0 != "-" })
    }
}
