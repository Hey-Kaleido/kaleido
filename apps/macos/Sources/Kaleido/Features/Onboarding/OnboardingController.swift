import AppKit
import SwiftUI

/// Greets on the whole screen, then shows the welcome window until it is completed, and again on request.
final class OnboardingController: NSObject, NSWindowDelegate {
    private static let completedKey = "onboarding.completed"
    private let model: AppModel
    private let finished: () -> Void
    private var window: NSWindow?
    private var greeting: NSWindow?
    private static let fade = 0.6

    /// Calls `finished` when the user completes the last page.
    init(model: AppModel, finished: @escaping () -> Void) {
        self.model = model
        self.finished = finished
    }

    /// True once the user reached the end.
    var isCompleted: Bool { UserDefaults.standard.bool(forKey: Self.completedKey) }

    /// Greets the first time and whenever the user asks for the welcome again; otherwise goes on where they left off.
    func show() {
        if let greeting { return greeting.makeKeyAndOrderFront(nil) }
        if window == nil, isCompleted || OnboardingPage.saved == nil { return greet() }
        open(at: OnboardingPage.saved ?? .you)
    }

    private func greet() {
        guard let screen = NSScreen.main else { return open(at: .you) }
        let cover = CoverWindow(contentRect: screen.frame, styleMask: .borderless, backing: .buffered, defer: false)
        cover.level = .screenSaver
        cover.backgroundColor = .black
        cover.isReleasedWhenClosed = false
        cover.contentView = NSHostingView(rootView: GreetingView { [weak self] in self?.endGreeting() })
        cover.setFrame(screen.frame, display: true)
        cover.alphaValue = 0
        greeting = cover
        NSApp.activate()
        cover.makeKeyAndOrderFront(nil)
        NSAnimationContext.runAnimationGroup { context in
            context.duration = Self.fade
            cover.animator().alphaValue = 1
        }
    }

    private func endGreeting() {
        guard let cover = greeting else { return }
        greeting = nil
        open(at: .you)
        Task {
            await NSAnimationContext.runAnimationGroup { context in
                context.duration = Self.fade
                cover.animator().alphaValue = 0
            }
            cover.close()
        }
    }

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

/// Borderless windows refuse the keyboard unless told otherwise.
private final class CoverWindow: NSWindow {
    override var canBecomeKey: Bool { true }
}
