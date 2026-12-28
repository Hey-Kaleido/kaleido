import AppIntents
import Foundation
import KaleidoBoard

/// Tells the app what the user pressed. The widget itself does nothing else.
struct AskKaleido: AppIntent {
    static let title: LocalizedStringResource = "Ask Kaleido"
    static let isDiscoverable = false

    /// Name of the request.
    @Parameter(title: "Request") var request: String

    /// Needed by the system.
    init() {}

    /// Asks for one thing.
    init(_ request: WidgetRequest) { self.request = request.rawValue }

    /// Sends the message, and gives the app a moment to write the new board before the widget is drawn again.
    func perform() async throws -> some IntentResult {
        guard let request = WidgetRequest(rawValue: request) else { return .result() }
        DistributedNotificationCenter.default().postNotificationName(.init(request.message), object: nil, deliverImmediately: true)
        try? await Task.sleep(for: .milliseconds(500))
        return .result()
    }
}
