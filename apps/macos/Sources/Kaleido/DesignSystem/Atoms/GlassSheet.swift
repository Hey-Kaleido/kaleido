import AppKit
import SwiftUI

/// Turns the window that holds it into one sheet of Liquid Glass, without a title.
struct GlassSheet: View {
    var body: some View {
        ZStack {
            WindowGlass()
            // Not the glass's own tint: macOS drops it while the window is inactive, and it does not follow light and dark.
            Color(nsColor: .windowBackgroundColor).opacity(0.6)
        }
    }
}

private struct WindowGlass: NSViewRepresentable {
    func makeNSView(context: Context) -> NSGlassEffectView { Sheet() }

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
