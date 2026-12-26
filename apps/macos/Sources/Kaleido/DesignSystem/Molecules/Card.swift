import SwiftUI

/// Grouped rows on a quiet surface, separated like a system list.
struct Card<Content: View>: View {
    /// Each child becomes a row.
    @ViewBuilder var content: Content

    var body: some View {
        VStack(spacing: 0) {
            Group(subviews: content) { rows in
                ForEach(Array(rows.enumerated()), id: \.element.id) { index, row in
                    if index > 0 { Divider().padding(.leading, 12) }
                    row.padding(.horizontal, 12).padding(.vertical, 9)
                }
            }
        }
        .frame(maxWidth: .infinity)
        .background(Palette.card, in: .rect(cornerRadius: Metrics.cardRadius, style: .continuous))
    }
}

/// Asks for a permission at the moment it is useful, and says why.
struct AccessRow: View {
    /// SF Symbol of the feature.
    let symbol: String
    /// Feature that needs access.
    let title: LocalizedStringKey
    /// What the user gets in return.
    let reason: LocalizedStringKey
    /// True when only System Settings can grant it now.
    let denied: Bool
    /// Asks, or opens System Settings.
    let action: () -> Void

    var body: some View {
        HStack(spacing: 12) {
            Image(systemName: symbol).font(.title2).foregroundStyle(.secondary).frame(width: 28)
            VStack(alignment: .leading, spacing: 2) {
                Text(title).font(.body.weight(.medium))
                Text(reason).font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
            }
            Spacer(minLength: 8)
            Button(denied ? "Open Settings" : "Allow", action: action).buttonStyle(.bordered).buttonBorderShape(.capsule).controlSize(.large)
        }
    }
}
