import Foundation
import KaleidoPorts
import ScreenCaptureKit

/// Records what the user chooses, with the sound of the Mac, to the Movies folder. The microphone is not recorded.
@MainActor
public final class SystemScreenRecorder: NSObject, ScreenRecorder {
    /// Called when a recording ends.
    public var onEnd: ((Result<URL, any Error>) -> Void)?
    private var stream: SCStream?
    private var output: SCRecordingOutput?
    private var file: URL?
    /// Limit of the H.264 encoder.
    private static let widest: CGFloat = 4096

    /// Creates the adapter; nothing is captured until asked.
    public override init() { super.init() }

    /// Shows the system picker and starts with what the user chooses.
    public func start() async throws -> Bool {
        guard stream == nil else { return true }
        guard let filter = try await ScreenChoice.ask() else { return false }
        let configuration = SCStreamConfiguration()
        let size = Self.fitted(filter.contentRect.size, scale: CGFloat(filter.pointPixelScale))
        (configuration.width, configuration.height) = (Int(size.width), Int(size.height))
        configuration.capturesAudio = true
        configuration.excludesCurrentProcessAudio = true
        let folder = URL.moviesDirectory.appending(path: "Kaleido")
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let file = folder.appending(path: Self.name(for: .now))
        let recording = SCRecordingOutputConfiguration()
        recording.outputURL = file
        let output = SCRecordingOutput(configuration: recording, delegate: self)
        let stream = SCStream(filter: filter, configuration: configuration, delegate: self)
        try stream.addRecordingOutput(output)
        (self.stream, self.output, self.file) = (stream, output, file)
        do { try await stream.startCapture() } catch {
            (self.stream, self.output, self.file) = (nil, nil, nil)
            throw error
        }
        return true
    }

    /// Finishes the file; `onEnd` brings it once it is complete.
    public func stop() async {
        do { try await stream?.stopCapture() } catch { end(.failure(error)) }
    }

    private func end(_ outcome: Result<Void, any Error>) {
        guard let file else { return }
        (stream, output, self.file) = (nil, nil, nil)
        onEnd?(outcome.map { file })
    }

    /// Even sizes within the encoder's limit, with the same proportions.
    static func fitted(_ size: CGSize, scale: CGFloat) -> CGSize {
        let width = size.width * scale, height = size.height * scale
        let shrink = min(1, widest / max(width, height, 1))
        func even(_ length: CGFloat) -> CGFloat { max(2, (length * shrink / 2).rounded(.down) * 2) }
        return CGSize(width: even(width), height: even(height))
    }

    /// Sorts by date in any file list.
    static func name(for date: Date) -> String {
        let stamp = date.formatted(
            .verbatim(
                "\(year: .defaultDigits)-\(month: .twoDigits)-\(day: .twoDigits) \(hour: .twoDigits(clock: .twentyFourHour, hourCycle: .zeroBased)).\(minute: .twoDigits).\(second: .twoDigits)",
                timeZone: .current, calendar: .init(identifier: .gregorian)))
        return "Kaleido \(stamp).mp4"
    }
}

extension SystemScreenRecorder: SCRecordingOutputDelegate, SCStreamDelegate {
    /// The file is complete.
    nonisolated public func recordingOutputDidFinishRecording(_ recordingOutput: SCRecordingOutput) { Task { @MainActor in end(.success(())) } }

    /// The file could not be written.
    nonisolated public func recordingOutput(_ recordingOutput: SCRecordingOutput, didFailWithError error: any Error) {
        Task { @MainActor in
            try? await stream?.stopCapture()
            end(.failure(error))
        }
    }

    /// The user stopped it from the menu bar, or what was recorded went away. The file is closed by its own delegate.
    nonisolated public func stream(_ stream: SCStream, didStopWithError error: any Error) {
        Task { @MainActor in
            try? await Task.sleep(for: .seconds(2))
            end(.failure(error))
        }
    }
}
