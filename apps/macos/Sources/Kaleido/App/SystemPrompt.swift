/// Marks the time a system dialog may be on screen, so the island does not close behind it.
enum SystemPrompt {
    /// Dialogs that may be open right now.
    private(set) static var open = 0

    /// Runs work that may show a system dialog.
    static func during<Result>(_ work: () async throws -> Result) async rethrows -> Result {
        open += 1
        defer { open -= 1 }
        return try await work()
    }
}
