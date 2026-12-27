import SwiftUI

/// A bar to drag that thickens under the pointer, like the system player.
struct Scrubber: View {
    /// What it changes.
    let name: LocalizedStringKey
    /// Position from 0 to 1.
    let fraction: Double
    /// Color of the filled part.
    var color = Color.white
    /// Receives each position while dragging.
    let change: (Double) -> Void
    /// Called once the user lets go.
    var commit: () -> Void = {}
    @State private var active = false
    @State private var width: CGFloat = 1

    var body: some View {
        ZStack(alignment: .leading) {
            Rectangle().fill(.white.opacity(0.2))
            Rectangle().fill(color).frame(width: width * min(max(0, fraction), 1))
        }
        .frame(height: active ? 9 : 6)
        .clipShape(.capsule)
        .frame(height: 16)
        .contentShape(.rect)
        .onGeometryChange(for: CGFloat.self, of: \.size.width) { width = max(1, $0) }
        .onHover { active = $0 }
        .gesture(DragGesture(minimumDistance: 0).onChanged { change(min(max(0, $0.location.x / width), 1)) }.onEnded { _ in commit() })
        .animation(Motion.peek, value: active)
        .accessibilityElement()
        .accessibilityLabel(name)
        .accessibilityValue(fraction.formatted(.percent.precision(.fractionLength(0))))
        .accessibilityAdjustableAction { direction in
            change(min(max(0, fraction + (direction == .increment ? 0.05 : -0.05)), 1))
            commit()
        }
    }
}
