import AppKit
import SwiftUI

/// Shows the welcome window until it is completed, and again on request.
final class OnboardingController: NSObject, NSWindowDelegate {
    private static let completedKey = "onboarding.completed"
    private let model: AppModel
    private let finished: () -> Void
    private var window: NSWindow?

    /// Calls `finished` when the user completes the last page.
    init(model: AppModel, finished: @escaping () -> Void) {
        self.model = model
        self.finished = finished
    }

    /// True once the user reached the end.
    var isCompleted: Bool { UserDefaults.standard.bool(forKey: Self.completedKey) }

    /// Starts over when the user asks for the welcome again; otherwise goes on where they left off.
    func show() { open(at: isCompleted ? .hello : .saved) }

    private func open(at page: OnboardingPage) {
        if window == nil {
            let window = NSWindow(
                contentRect: NSRect(x: 0, y: 0, width: 640, height: 560), styleMask: [.titled, .closable, .fullSizeContentView], backing: .buffered,
                defer: false)
            window.titlebarAppearsTransparent = true
            window.titleVisibility = .hidden
            window.title = "Kaleido"
            window.backgroundColor = .black
            window.isMovableByWindowBackground = true
            window.isReleasedWhenClosed = false
            window.delegate = self
            window.contentView = NSHostingView(
                rootView: OnboardingView(model: model, page: page) { [weak self] in
                    UserDefaults.standard.set(true, forKey: Self.completedKey)
                    self?.window?.close()
                    self?.finished()
                })
            window.center()
            self.window = window
        }
        NSApp.activate()
        window?.makeKeyAndOrderFront(nil)
    }

    /// Closing early leaves the welcome pending.
    func windowWillClose(_ notification: Notification) {
        window = nil
    }
}
