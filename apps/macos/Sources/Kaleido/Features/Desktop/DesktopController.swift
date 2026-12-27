import AppKit
import KaleidoCore
import SwiftUI

/// Puts widgets and wallpaper on the desktop. The wallpaper of macOS is never changed.
final class DesktopController {
    private let model: AppModel
    private var widgets: [WidgetKind: NSPanel] = [:]
    private var wallpapers: [CGRect: (panel: NSPanel, scene: WallpaperScene)] = [:]

    /// Shows nothing until the first `sync()`.
    init(model: AppModel) { self.model = model }

    /// Makes the desktop match the settings, the screens and the power. Cheap when nothing changed; call about once per second.
    func sync() {
        syncWidgets()
        syncWallpaper()
    }

    /// Views on the desktop, for snapshots.
    var contentViews: [(name: String, view: NSView)] {
        widgets.compactMap { kind, panel in panel.contentView.map { ("widget-\(kind)", $0) } }
            + wallpapers.values.prefix(1).compactMap { pair in pair.panel.contentView.map { ("wallpaper", $0) } }
    }

    private func syncWidgets() {
        let wanted = model.desktop.widgets
        for (kind, panel) in widgets where !wanted.contains(where: { $0.kind == kind }) {
            panel.close()
            widgets[kind] = nil
        }
        for widget in wanted {
            let frame = Self.frame(widget.kind, x: widget.x, y: widget.y)
            if let panel = widgets[widget.kind] {
                // The user may be dragging it.
                if panel.frame != frame, NSEvent.pressedMouseButtons == 0 { panel.setFrame(frame, display: true, animate: true) }
                continue
            }
            let panel = Self.panel(frame, level: .desktopIconWindow)
            panel.hasShadow = true
            panel.contentView = NSHostingView(
                rootView: WidgetView(model: model, kind: widget.kind) { [weak self, weak panel] in
                    guard let panel else { return }
                    let area = DesktopModel.frame
                    self?.model.desktop.move(widget.kind, to: CGPoint(x: panel.frame.minX - area.minX, y: area.maxY - panel.frame.maxY))
                    self?.sync()
                })
            panel.orderFrontRegardless()
            widgets[widget.kind] = panel
        }
    }

    private func syncWallpaper() {
        let wallpaper = model.desktop.wallpaper, screens = wallpaper == .system ? [] : NSScreen.screens.map(\.frame)
        for (frame, pair) in wallpapers where !screens.contains(frame) {
            pair.panel.close()
            wallpapers[frame] = nil
        }
        for frame in screens where wallpapers[frame] == nil {
            let panel = Self.panel(frame, level: .desktopWindow), scene = WallpaperScene()
            panel.ignoresMouseEvents = true
            panel.contentView = NSHostingView(rootView: WallpaperView(scene: scene, desktop: model.desktop))
            panel.orderFrontRegardless()
            wallpapers[frame] = (panel, scene)
        }
        for (panel, scene) in wallpapers.values {
            let moment = WallpaperMoment(
                isCovered: !panel.occlusionState.contains(.visible), savesPower: ProcessInfo.processInfo.isLowPowerModeEnabled,
                reducesMotion: NSWorkspace.shared.accessibilityDisplayShouldReduceMotion)
            let moves = wallpaperMoves(moment: moment)
            if moves != scene.moves { scene.moves = moves }
        }
    }

    private static func frame(_ kind: WidgetKind, x: Int32, y: Int32) -> CGRect {
        let size = widgetSize(kind: kind), area = DesktopModel.frame
        return CGRect(
            x: area.minX + CGFloat(x), y: area.maxY - CGFloat(y) - CGFloat(size.height), width: CGFloat(size.width),
            height: CGFloat(size.height))
    }

    /// One step above what macOS draws at that level, so icons stay over the wallpaper and below the widgets.
    private static func panel(_ frame: CGRect, level: CGWindowLevelKey) -> NSPanel {
        let panel = NSPanel(contentRect: frame, styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
        panel.level = .init(rawValue: Int(CGWindowLevelForKey(level)) + 1)
        panel.collectionBehavior = [.canJoinAllSpaces, .stationary, .ignoresCycle]
        panel.isOpaque = false
        panel.backgroundColor = .clear
        panel.hasShadow = false
        panel.hidesOnDeactivate = false
        panel.isReleasedWhenClosed = false
        return panel
    }
}
