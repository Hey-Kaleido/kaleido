import ScreenCaptureKit

/// Asks the user what may be captured, with the system's own picker. Only that is captured, so no standing permission is needed.
@MainActor
final class ScreenChoice: NSObject, SCContentSharingPickerObserver {
    /// Nobody changes a filter once it is made.
    private struct Chosen: @unchecked Sendable { let filter: SCContentFilter? }
    private var answer: CheckedContinuation<Chosen, any Error>?

    /// The chosen screen, window or app; nil when the user changes their mind.
    static func ask() async throws -> SCContentFilter? {
        let choice = ScreenChoice(), picker = SCContentSharingPicker.shared
        guard !picker.isActive else { return nil }
        var configuration = SCContentSharingPickerConfiguration()
        configuration.allowedPickerModes = [.singleDisplay, .singleWindow, .singleApplication]
        picker.defaultConfiguration = configuration
        picker.add(choice)
        picker.isActive = true
        defer {
            picker.remove(choice)
            picker.isActive = false
        }
        let chosen = try await withCheckedThrowingContinuation {
            choice.answer = $0
            picker.present()
        }
        return chosen.filter
    }

    private func finish(_ result: Result<Chosen, any Error>) {
        answer?.resume(with: result)
        answer = nil
    }

    nonisolated func contentSharingPicker(_ picker: SCContentSharingPicker, didUpdateWith filter: SCContentFilter, for stream: SCStream?) {
        let chosen = Chosen(filter: filter)
        Task { @MainActor in finish(.success(chosen)) }
    }

    nonisolated func contentSharingPicker(_ picker: SCContentSharingPicker, didCancelFor stream: SCStream?) {
        Task { @MainActor in finish(.success(Chosen(filter: nil))) }
    }

    nonisolated func contentSharingPickerStartDidFailWithError(_ error: any Error) { Task { @MainActor in finish(.failure(error)) } }
}
