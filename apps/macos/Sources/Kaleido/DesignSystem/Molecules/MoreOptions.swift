import SwiftUI

/// A form row that reveals rare options below it, each on its own row.
struct MoreOptions<Content: View>: View {
    /// Rows to reveal.
    @ViewBuilder let content: Content
    @State private var isOpen = Self.startsOpen
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    private static var startsOpen: Bool {
        #if DEBUG
            ProcessInfo.processInfo.arguments.contains("--snapshots")
        #else
            false
        #endif
    }

    /// `DisclosureGroup` would squeeze every option into one form row.
    var body: some View {
        Button {
            withAnimation(Motion.pick(.snappy, reduce: reduceMotion)) { isOpen.toggle() }
        } label: {
            HStack {
                Text("More options")
                Spacer()
                Image(systemName: "chevron.right").font(.caption.weight(.semibold)).foregroundStyle(.secondary)
                    .rotationEffect(.degrees(isOpen ? 90 : 0))
            }
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityValue(isOpen ? Text("Expanded") : Text("Collapsed"))
        if isOpen { content }
    }
}
