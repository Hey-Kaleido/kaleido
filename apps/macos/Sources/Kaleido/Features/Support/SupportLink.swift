import SwiftUI

/// Voluntary one-time payment that funds the project. It unlocks nothing.
struct SupportLink: View {
    /// Payment page, opened in the browser. Kaleido sends nothing to it.
    static let page = URL(string: "https://buy.stripe.com/fZucN66v69rX6ohf5Hg3600")

    var body: some View {
        if let page = Self.page {
            Link(destination: page) { label }.buttonStyle(.plain)
        }
    }

    private var label: some View {
        HStack(spacing: 8) {
            Image(systemName: "heart.fill").foregroundStyle(Palette.blush).frame(width: 20)
            Text("Support Kaleido").lineLimit(1)
            Spacer(minLength: 0)
            Image(systemName: "arrow.up.right").font(.caption.weight(.semibold)).foregroundStyle(.secondary).accessibilityHidden(true)
        }
        .padding(.horizontal, 10).padding(.vertical, 8)
        .contentShape(.rect)
    }
}
