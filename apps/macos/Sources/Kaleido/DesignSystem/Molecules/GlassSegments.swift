import SwiftUI

/// Segmented control with a glass bubble that slides to the selection and follows a drag.
struct GlassSegments<Value: Hashable, Label: View>: View {
    /// Options in display order.
    let values: [Value]
    /// Highlighted option; none hides the bubble.
    let selection: Value?
    /// Glass needs something behind it to refract; on the black island use a solid track.
    var floating = true
    /// Height of each segment.
    var height: CGFloat = 30
    /// Called on click, drag end or accessibility action.
    let select: (Value) -> Void
    /// Content of one segment.
    @ViewBuilder let label: (Value) -> Label

    @State private var width: CGFloat = 0
    @State private var dragged: CGFloat?
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    private let inset: CGFloat = 3
    private var step: CGFloat { max(0, width - inset * 2) / CGFloat(max(1, values.count)) }
    private var selectedIndex: Int? { selection.flatMap(values.firstIndex(of:)) }

    var body: some View {
        ZStack(alignment: .leading) {
            if let selectedIndex {
                Capsule()
                    .fill(.white.opacity(dragged == nil ? 0.92 : 0.35))
                    .frame(width: step)
                    .shadow(color: .black.opacity(0.18), radius: 3, y: 1)
                    .scaleEffect(x: dragged == nil ? 1 : 1.06, y: dragged == nil ? 1 : 1.18)
                    .offset(x: dragged ?? CGFloat(selectedIndex) * step)
            }
            HStack(spacing: 0) {
                ForEach(Array(values.enumerated()), id: \.offset) { index, value in
                    label(value)
                        .foregroundStyle(index == selectedIndex && dragged == nil ? Color.black : .white)
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                        .contentShape(.rect)
                        .accessibilityElement(children: .combine)
                        .accessibilityAddTraits(index == selectedIndex ? [.isButton, .isSelected] : .isButton)
                        .accessibilityAction { select(value) }
                }
            }
        }
        .frame(height: height)
        .padding(inset)
        .background(floating ? Palette.smoke : Palette.card, in: .capsule)
        .glassEffect(floating ? .regular.interactive() : .identity, in: .capsule)
        .onGeometryChange(for: CGFloat.self, of: \.size.width) { width = $0 }
        .gesture(drag)
        .tick(on: selection)
        .animation(Motion.pick(Motion.bubble, reduce: reduceMotion), value: selection)
        .animation(Motion.pick(Motion.bubble, reduce: reduceMotion), value: dragged == nil)
    }

    private var drag: some Gesture {
        DragGesture(minimumDistance: 0)
            .onChanged { value in
                guard selectedIndex != nil, dragged != nil || abs(value.translation.width) > 4 else { return }
                dragged = min(max(0, value.location.x - inset - step / 2), step * CGFloat(values.count - 1))
            }
            .onEnded { value in
                guard step > 0 else { return }
                let center = dragged.map { $0 + step / 2 } ?? value.location.x - inset
                dragged = nil
                select(values[min(max(0, Int(center / step)), values.count - 1)])
            }
    }
}
