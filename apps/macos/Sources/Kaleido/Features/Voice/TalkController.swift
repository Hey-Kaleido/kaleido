import AppKit
import KaleidoInfrastructure
import SwiftUI

/// Runs a request made by holding the shortcut: a floating window listens, and the island receives the words.
final class TalkController {
    private let assistant: AssistantModel
    private let talk = TalkModel()
    private let panel: NSPanel
    private var escapes: [GlobalHotkey] = []
    private var landing: Task<Void, Never>?
    private static let reading = Duration.seconds(2.2)
    private static let farewell = Duration.seconds(0.4)

    /// Builds the window without showing it.
    init(assistant: AssistantModel) {
        self.assistant = assistant
        panel = NSPanel(contentRect: .zero, styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
        // Below the island, so the drop disappears behind it.
        panel.level = .init(rawValue: NSWindow.Level.mainMenu.rawValue + 2)
        panel.collectionBehavior = [.canJoinAllSpaces, .stationary, .fullScreenAuxiliary, .ignoresCycle]
        panel.isOpaque = false
        panel.backgroundColor = .clear
        panel.hasShadow = false
        panel.ignoresMouseEvents = true
        panel.hidesOnDeactivate = false
        panel.isReleasedWhenClosed = false
        panel.title = "Kaleido Voice"
        let host = NSHostingView(rootView: TalkView(talk: talk, assistant: assistant))
        host.sizingOptions = []
        panel.contentView = host
    }

    /// The hosted view, for snapshots.
    var contentView: NSView? { panel.contentView }

    /// Listens until the shortcut is released and carries out the request. `landed` runs when the words reach the island.
    /// Returns false when nothing was sent.
    func run(landed: @escaping () -> Void) async -> Bool {
        guard !assistant.isListening, let screen = NSScreen.screens.first else { return false }
        landing?.cancel()
        landing = nil
        panel.setFrame(screen.frame, display: true)
        panel.orderFrontRegardless()
        talk.phase = .listening
        escapes = [.escape, .escapeWithShortcut, .escapeWithOption].map { key in GlobalHotkey(key, down: { [assistant] in assistant.cancel() }) }
        assistant.onHeard = { [weak self] in self?.send(landed) }
        await assistant.listen(holding: true, apart: true)
        assistant.onHeard = {}
        escapes = []
        if let landing {
            await landing.value
            return true
        }
        if let feedback = assistant.feedback, feedback.isProblem {
            assistant.cancel()
            talk.phase = .problem(feedback.text)
            try? await Task.sleep(for: Self.reading)
        }
        await hide()
        return false
    }

    private func send(_ landed: @escaping () -> Void) {
        escapes = []
        talk.words = assistant.input
        talk.phase = .sending
        talk.flights += 1
        landing = Task {
            try? await Task.sleep(for: TalkModel.flight)
            landed()
            await hide()
        }
    }

    private func hide() async {
        talk.phase = .hidden
        try? await Task.sleep(for: Self.farewell)
        if talk.phase == .hidden { panel.orderOut(nil) }
    }
}
