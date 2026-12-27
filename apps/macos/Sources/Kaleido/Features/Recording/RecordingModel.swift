import Foundation
import KaleidoPorts
import Observation

/// A recording of the screen made by Kaleido.
@Observable
final class RecordingModel {
    @ObservationIgnored private let recorder: any ScreenRecorder
    /// When the current recording started, if there is one.
    private(set) var startedAt: Date?
    /// Called with each finished file.
    @ObservationIgnored var onFile: (URL) -> Void = { _ in }
    /// Called when a recording is lost, with the reason.
    @ObservationIgnored var onProblem: (String) -> Void = { _ in }

    /// Uses `recorder` only when asked.
    init(recorder: any ScreenRecorder) {
        self.recorder = recorder
        recorder.onEnd = { [weak self] in self?.end($0) }
    }

    /// Lets the user choose what to record and starts. Returns what went wrong, if anything.
    func start() async -> String? {
        guard startedAt == nil else { return nil }
        do {
            if try await SystemPrompt.during({ try await recorder.start() }) { startedAt = .now }
            return nil
        } catch { return Self.explain(error) }
    }

    /// Finishes the file.
    func stop() async { await recorder.stop() }

    private func end(_ result: Result<URL, any Error>) {
        startedAt = nil
        switch result {
        case .success(let file): onFile(file)
        case .failure(let error): onProblem(Self.explain(error))
        }
    }

    private static func explain(_ error: any Error) -> String { String(localized: "Could not record. \(error.localizedDescription)") }
}
