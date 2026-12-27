import AppKit
import KaleidoInfrastructure
import SwiftUI

private final class IslandPanel: NSPanel {
    override var canBecomeKey: Bool { true }
}

/// Hosts the island in a clear panel above the menu bar. The panel never activates the app.
final class IslandController {
    private static let canvas = NSSize(width: 760, height: 760)
    private let model: AppModel
    private let panel: NSPanel
    private var hotkey: GlobalHotkey?
    private var rightOption: RightOptionKey?
    private let talking: TalkController
    private var monitors: [Any] = []
    private var retirement: Task<Void, Never>?

    /// Builds the panel without showing it.
    init(model: AppModel) {
        self.model = model
        talking = TalkController(assistant: model.assistant)
        panel = IslandPanel(
            contentRect: NSRect(origin: .zero, size: Self.canvas), styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
        panel.level = .init(rawValue: NSWindow.Level.mainMenu.rawValue + 3)
        panel.collectionBehavior = [.canJoinAllSpaces, .stationary, .fullScreenAuxiliary, .ignoresCycle]
        panel.isOpaque = false
        panel.backgroundColor = .clear
        panel.hasShadow = false
        panel.isMovable = false
        panel.hidesOnDeactivate = false
        panel.isReleasedWhenClosed = false
        panel.title = "Kaleido"
        let host = NSHostingView(
            rootView: IslandView(model: model, expand: { [weak self] in self?.open() }, escape: { [weak self] in self?.escape() }))
        host.sizingOptions = []
        panel.contentView = host
    }

    /// Keeps the island open while snapshots are taken.
    var isPinned = false

    /// The hosted view, for snapshots.
    var contentView: NSView? { panel.contentView }

    /// Puts the island on screen and starts the global shortcut.
    func show() {
        guard !model.island.isPresent else { return }
        place()
        panel.orderFrontRegardless()
        model.island.isPresent = true
        let talk = TalkKey(
            hold: { [weak self] in self?.talk() },
            release: { [weak self] held in held ? self?.model.assistant.release() : self?.tapped() })
        hotkey = GlobalHotkey(.k, down: talk.down, up: talk.up)
        listenToRightOption()
        NotificationCenter.default.addObserver(forName: NSApplication.didChangeScreenParametersNotification, object: nil, queue: .main) {
            [weak self] _ in
            MainActor.assumeIsolated { self?.place() }
        }
        NotificationCenter.default.addObserver(forName: NSWindow.didResignKeyNotification, object: panel, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.leave() }
        }
        NotificationCenter.default.addObserver(forName: NSWindow.didBecomeKeyNotification, object: panel, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.model.island.isPassive = false }
        }
    }

    /// A tap opens the island, or closes it when it already has the keyboard.
    private func tapped() { model.island.isExpanded && panel.isKeyWindow ? collapse() : expand() }

    /// The floating window for voice, for snapshots.
    var voiceView: NSView? { talking.contentView }

    /// Listens in the floating window. The island opens only when the result does not fit in it closed.
    func talk() {
        collapse()
        model.isDayRequested = false
        Task {
            let isSent = await talking.run { [model] in model.island.catches += 1 }
            guard isSent else { return }
            if model.assistant.needsRoom { model.island.show(.assistant) } else if !model.isDayRequested { return }
            model.isDayRequested = false
            // Never takes the keyboard: the user may be typing elsewhere by now.
            expand(takingFocus: false)
        }
    }

    /// Follows the setting for holding the right ⌥ key.
    private func listenToRightOption() {
        withObservationTracking {
            let wanted = model.presence.settings.talkWithRightOption && model.presence.authorized
            if wanted, rightOption == nil {
                let key = TalkKey(hold: { [weak self] in self?.talk() }, release: { [weak self] held in if held { self?.model.assistant.release() } })
                rightOption = RightOptionKey(down: key.down, up: key.up, typed: key.abandon)
            } else if !wanted {
                rightOption = nil
            }
        } onChange: { [weak self] in
            Task { @MainActor in self?.listenToRightOption() }
        }
    }

    /// Opens the page about what the closed island shows.
    private func open() {
        model.showFocus()
        expand()
    }

    /// Opens the island. Without focus it never captures what the user is typing elsewhere.
    func expand(takingFocus: Bool = true) {
        guard model.island.isPresent else { return }
        if !model.island.isExpanded {
            model.prepareToOpen()
            model.island.isPassive = !takingFocus
        }
        if takingFocus { panel.makeKeyAndOrderFront(nil) }
        guard !model.island.isExpanded else { return }
        model.island.isExpanded = true
        if model.island.isPassive { retireWhenIgnored() }
        watchPointer()
        Task { await model.day.reload() }
    }

    /// Closes the island and gives the keyboard back. Unfinished requests are kept.
    func collapse() {
        guard model.island.isExpanded, !isPinned else { return }
        retirement?.cancel()
        // Before it closes, so the closed island never shows what was just seen.
        model.notices.markSeen()
        model.refreshFocus()
        model.island.isExpanded = false
        model.island.isPassive = false
        model.island.gaze = .zero
        monitors.forEach(NSEvent.removeMonitor)
        monitors = []
        if panel.isKeyWindow {
            panel.orderOut(nil)
            panel.orderFrontRegardless()
        }
    }

    /// Closes the island only if it opened by itself and nobody used it.
    func retire() {
        if model.island.isPassive { collapse() }
    }

    /// The user went elsewhere. System dialogs and an unread request do not count.
    private func leave() {
        if SystemPrompt.open == 0, !model.island.isPassive { collapse() }
    }

    /// Steps aside after a while; the closed island keeps asking for attention.
    private func retireWhenIgnored() {
        retirement?.cancel()
        retirement = Task {
            repeat { try? await Task.sleep(for: .seconds(12)) } while !Task.isCancelled && model.island.isHovering && model.island.isPassive
            if !Task.isCancelled { retire() }
        }
    }

    private func escape() {
        if !model.assistant.cancel() { collapse() }
    }

    private func place() {
        guard let screen = NSScreen.screens.first else { return }
        let housing = screen.safeAreaInsets.top > 0
        let sides = (screen.auxiliaryTopLeftArea?.width ?? 0) + (screen.auxiliaryTopRightArea?.width ?? 0)
        model.island.notchWidth = housing ? screen.frame.width - sides : 0
        model.island.barHeight = max(26, housing ? screen.safeAreaInsets.top : screen.frame.maxY - screen.visibleFrame.maxY)
        let origin = NSPoint(x: screen.frame.midX - Self.canvas.width / 2, y: screen.frame.maxY - Self.canvas.height)
        panel.setFrame(NSRect(origin: origin, size: Self.canvas), display: true)
    }

    /// While open, the mark follows the pointer and a click elsewhere closes the island.
    private func watchPointer() {
        let look = { [weak self] in
            guard let self else { return }
            let pointer = NSEvent.mouseLocation, frame = panel.frame
            let dx = pointer.x - (frame.midX - 235), dy = frame.maxY - 36 - pointer.y
            let distance = max(1, hypot(dx, dy)), pull = min(1, distance / 220)
            model.island.gaze = CGSize(width: dx / distance * pull, height: dy / distance * pull)
        }
        let moves = NSEvent.addGlobalMonitorForEvents(matching: .mouseMoved) { _ in MainActor.assumeIsolated(look) }
        let ownMoves = NSEvent.addLocalMonitorForEvents(matching: .mouseMoved) { event in
            MainActor.assumeIsolated(look)
            return event
        }
        let clicks = NSEvent.addGlobalMonitorForEvents(matching: [.leftMouseDown, .rightMouseDown]) { [weak self] _ in
            MainActor.assumeIsolated { self?.leave() }
        }
        monitors = [moves, ownMoves, clicks].compactMap(\.self)
    }
}
