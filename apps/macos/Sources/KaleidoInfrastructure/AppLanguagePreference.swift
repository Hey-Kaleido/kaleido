import AppKit

/// The language macOS uses for this app alone, the same one as in Language & Region.
@MainActor
public enum AppLanguagePreference {
    private static let key = "AppleLanguages"

    /// Two letters; empty follows the Mac.
    public static var current: String {
        let own = Bundle.main.bundleIdentifier.flatMap { UserDefaults.standard.persistentDomain(forName: $0)?[key] as? [String] }
        return own?.first.map(letters) ?? ""
    }

    /// Two letters of the language on screen now.
    public static var shown: String { letters(Bundle.main.preferredLocalizations.first ?? "en") }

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
    nonisolated static func order(_ languages: [String], first code: String) -> [String] {
        let own = languages.filter { letters($0) == code }
        return (own.isEmpty ? [code] : own) + languages.filter { letters($0) != code }
    }

    nonisolated private static func letters(_ language: String) -> String { String(language.prefix { $0 != "-" && $0 != "_" }) }
}
