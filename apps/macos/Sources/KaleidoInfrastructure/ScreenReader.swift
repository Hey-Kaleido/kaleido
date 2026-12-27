import AppKit
import KaleidoPorts
import ScreenCaptureKit
import Vision

/// Copies what is on the screen: text, codes and colors. The image is read on this Mac and never saved.
enum ScreenReader {
    /// Copies the text and the codes in what the user chooses.
    @MainActor
    static func read() async throws -> ToolOutcome {
        guard let filter = try await ScreenChoice.ask() else { return .cancelled }
        let configuration = SCStreamConfiguration()
        configuration.width = Int(filter.contentRect.width * CGFloat(filter.pointPixelScale))
        configuration.height = Int(filter.contentRect.height * CGFloat(filter.pointPixelScale))
        configuration.showsCursor = false
        let image = try await SCScreenshotManager.captureImage(contentFilter: filter, configuration: configuration)
        let text = try await text(in: image)
        guard !text.isEmpty else { return .copied("") }
        copy(text)
        return .copied(text)
    }

    /// Copies the color under the system's magnifier, such as #FF5B2E.
    @MainActor
    static func pickColor() async -> ToolOutcome {
        guard let color = await NSColorSampler().sample()?.usingColorSpace(.sRGB) else { return .cancelled }
        let code = hex(red: color.redComponent, green: color.greenComponent, blue: color.blueComponent)
        copy(code)
        return .copied(code)
    }

    /// Codes first, then the lines from top to bottom.
    static func text(in image: CGImage) async throws -> String {
        var words = RecognizeTextRequest()
        words.automaticallyDetectsLanguage = true
        async let lines = words.perform(on: image)
        async let codes = DetectBarcodesRequest().perform(on: image)
        let found = try await codes.compactMap(\.payloadString) + lines.compactMap { $0.topCandidates(1).first?.string }
        return found.joined(separator: "\n")
    }

    static func hex(red: Double, green: Double, blue: Double) -> String {
        "#" + [red, green, blue].map { String(format: "%02X", Int((min(max($0, 0), 1) * 255).rounded())) }.joined()
    }

    @MainActor
    private static func copy(_ text: String) {
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(text, forType: .string)
    }
}
