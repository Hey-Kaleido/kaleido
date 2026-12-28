import AppKit
import KaleidoCore
import SwiftUI

/// Puts a wallpaper below the icons of the desktop. The wallpaper of macOS is never changed.
final class DesktopController {
    private let model: AppModel
    private var wallpapers: [CGRect: (panel: NSPanel, scene: WallpaperScene)] = [:]

    /// Shows nothing until the first `sync()`.
    init(model: AppModel) { self.model = model }

    /// The wallpaper, for snapshots.
    var contentView: NSView? { wallpapers.values.first?.panel.contentView }

    /// Makes the desktop match the settings, the screens and the power. Cheap when nothing changed; call about once per second.
    func sync() {
        let wallpaper = model.desktop.wallpaper, screens = wallpaper == .system ? [] : NSScreen.screens.map(\.frame)
        for (frame, pair) in wallpapers where !screens.contains(frame) {
            pair.panel.close()
            wallpapers[frame] = nil
        }
        for frame in screens where wallpapers[frame] == nil {
            let panel = Self.panel(frame), scene = WallpaperScene()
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

    /// One step above what macOS draws there, so the icons stay over it.
    private static func panel(_ frame: CGRect) -> NSPanel {
        let panel = NSPanel(contentRect: frame, styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
        panel.level = .init(rawValue: Int(CGWindowLevelForKey(.desktopWindow)) + 1)
        panel.collectionBehavior = [.canJoinAllSpaces, .stationary, .ignoresCycle]
        panel.isOpaque = false
        panel.backgroundColor = .clear
        panel.hasShadow = false
        panel.hidesOnDeactivate = false
        panel.isReleasedWhenClosed = false
        return panel
    }
}
