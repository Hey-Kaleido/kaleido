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
        HStack(spacing: 12) {
            Image(systemName: "heart.fill").font(.system(size: 14, weight: .semibold)).foregroundStyle(.black)
                .frame(width: 30, height: 30).background(Palette.blush, in: .circle)
            VStack(alignment: .leading, spacing: 1) {
                Text("Support Kaleido").font(.body.weight(.medium)).foregroundStyle(.primary)
                Text("Helps keep it free").font(.caption).foregroundStyle(.secondary).lineLimit(1)
            }
            Spacer(minLength: 0)
            Image(systemName: "arrow.up.right").font(.caption.weight(.semibold)).foregroundStyle(.secondary).accessibilityHidden(true)
        }
        .padding(10)
        .background(Palette.blush.opacity(0.16), in: .rect(cornerRadius: 12, style: .continuous))
        .contentShape(.rect)
    }
}
