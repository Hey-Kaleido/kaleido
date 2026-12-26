import AppKit
import KaleidoPorts

/// Runs scripts with the system's own interpreter.
enum OSAScript {
    /// Whether the user already lets Kaleido control an app. Never asks.
    @concurrent
    static func isAllowed(_ bundleID: String) async -> Bool {
        let target = NSAppleEventDescriptor(bundleIdentifier: bundleID)
        return AEDeterminePermissionToAutomateTarget(target.aeDesc, typeWildCard, typeWildCard, false) == noErr
    }

    /// Runs a script to the end and returns what it printed.
    @concurrent
    @discardableResult
    static func run(_ arguments: [String]) async throws -> String {
        let process = Process(), output = Pipe(), errors = Pipe()
        process.executableURL = URL(filePath: "/usr/bin/osascript")
        process.arguments = arguments
        process.standardOutput = output
        process.standardError = errors
        try process.run()
        let data = output.fileHandleForReading.readDataToEndOfFile()
        let message = String(decoding: errors.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self)
        process.waitUntilExit()
        guard process.terminationStatus == 0 else {
            throw message.contains("-1743") ? PlayerError.notAllowed : PlayerError.failed
        }
        return String(decoding: data, as: UTF8.self).trimmingCharacters(in: .newlines)
    }
}
