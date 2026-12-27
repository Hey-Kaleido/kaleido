import AppKit
import SwiftUI

/// Turns the window that holds it into one sheet of Liquid Glass, without a title.
struct GlassSheet: NSViewRepresentable {
    /// Creates the glass that fills the window.
    func makeNSView(context: Context) -> NSGlassEffectView {
        let sheet = Sheet()
        // Enough of the window's own color to read over any wallpaper.
        sheet.tintColor = .windowBackgroundColor.withAlphaComponent(0.6)
        return sheet
    }

    /// Nothing to update: the glass has no state.
    func updateNSView(_ view: NSGlassEffectView, context: Context) {}

    private final class Sheet: NSGlassEffectView {
        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            guard let window else { return }
            window.styleMask.insert(.fullSizeContentView)
            window.titleVisibility = .hidden
            window.titlebarAppearsTransparent = true
            window.titlebarSeparatorStyle = .none
            // An empty toolbar moves the window buttons inside the sidebar.
            window.toolbar = NSToolbar()
            window.toolbarStyle = .unified
            window.isOpaque = false
            window.backgroundColor = .clear
            window.isMovableByWindowBackground = true
        }
    }
}
