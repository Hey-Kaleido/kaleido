import SwiftUI

/// Entry point. The app lives in the island and the menu bar, without a Dock icon.
@main
struct KaleidoApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate

    /// Menu bar extra and settings window.
    var body: some Scene {
        MenuBarExtra {
            Button("Open Kaleido") { delegate.open() }
            Button("Welcome…") { delegate.welcome.show() }
            Divider()
            SettingsLink { Text("Settings…") }.keyboardShortcut(",")
            UpdatesMenuItem(model: delegate.model.updates)
            if let page = SupportLink.page { Link("Support Kaleido", destination: page) }
            Button("Quit Kaleido") { NSApp.terminate(nil) }.keyboardShortcut("q")
        } label: {
            MenuBarIcon(awake: delegate.model.presence.isAwake)
        }
        Settings { SettingsView(model: delegate.model) }
    }
}

private struct MenuBarIcon: View {
    let awake: Bool

    var body: some View {
        Image(nsImage: Self.image(awake: awake)).accessibilityLabel(awake ? "Kaleido, Mac kept awake" : "Kaleido")
    }

    private static func image(awake: Bool) -> NSImage {
        let image = NSImage(size: NSSize(width: 18, height: 18), flipped: true) { rect in
            NSColor.black.withAlphaComponent(awake ? 1 : 0.6).setFill()
            for piece in [MarkPiece.stem, .upper, .lower] { NSBezierPath(cgPath: piece.path(in: rect).cgPath).fill() }
            return true
        }
        image.isTemplate = true
        return image
    }
}

/// Owns the objects that live as long as the app.
final class AppDelegate: NSObject, NSApplicationDelegate {
    /// Whole app state.
    let model = AppModel()
    /// The island's window.
    lazy var controller = IslandController(model: model)
    /// Widgets and wallpaper.
    lazy var desktop = DesktopController(model: model)
    /// The welcome window.
    lazy var welcome = OnboardingController(model: model) { [weak self] in self?.enter() }

    /// Shows the island, or the welcome window until it is completed.
    func applicationDidFinishLaunching(_ notification: Notification) {
        model.onAttention = { [weak self] in
            guard let self, !model.island.isExpanded else { return }
            controller.expand(takingFocus: false)
        }
        model.onRelax = { [weak self] in
            self?.controller.retire()
        }
        #if DEBUG
            if UpdateRehearsal.runIfRequested() { return }
            if Stage.runIfRequested(model: model, controller: controller) { return }
            if DebugSnapshot.runIfRequested(model: model, controller: controller) { return }
        #endif
        model.onTick = { [weak self] in self?.desktop.sync() }
        welcome.isCompleted ? controller.show() : welcome.show()
    }

    /// Opens the island, or goes back to an unfinished welcome.
    func open() { welcome.isCompleted ? controller.expand() : welcome.show() }

    /// Lets the island slide in before opening it.
    private func enter() {
        controller.show()
        Task {
            try? await Task.sleep(for: .seconds(1.1))
            controller.expand()
        }
    }
}
