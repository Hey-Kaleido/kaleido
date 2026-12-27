import KaleidoCore
import SwiftUI

/// Texts copied lately. A click copies one again.
struct ClipsCard: View {
    /// Feature state.
    let model: ClipsModel
    @State private var copied: UInt64?
    private static let tallest: CGFloat = 300
    private static let rowHeight: CGFloat = 46

    var body: some View {
        if !model.isOn {
            Card {
                AccessRow(
                    symbol: "list.clipboard", title: "Remember what I copy",
                    reason: "The last 30 texts, in memory until you quit. What your password manager marks as private is left out.", denied: false
                ) { model.isOn = true }
            }
        } else if model.items.isEmpty {
            Card { Text("Copy something and it will show up here.").foregroundStyle(.secondary).frame(maxWidth: .infinity, alignment: .leading) }
        } else {
            VStack(spacing: 8) {
                ScrollView { Card { ForEach(model.items, id: \.id, content: row) } }
                    .scrollBounceBehavior(.basedOnSize)
                    .frame(height: min(CGFloat(model.items.count) * Self.rowHeight, Self.tallest))
                    .clipShape(.rect(cornerRadius: Metrics.cardRadius, style: .continuous))
                Button("Forget all", action: model.clear).buttonStyle(.plain).font(.callout).foregroundStyle(.secondary)
                    .frame(maxWidth: .infinity, alignment: .trailing).padding(.horizontal, 12)
            }
            .animation(Motion.content, value: model.items)
        }
    }

    private func row(_ clip: Clip) -> some View {
        HStack(spacing: 12) {
            Button {
                model.copy(clip)
                copied = clip.id
            } label: {
                HStack(spacing: 12) {
                    Image(systemName: copied == clip.id ? "checkmark" : clip.text.hasPrefix("http") ? "link" : "doc.on.doc")
                        .foregroundStyle(copied == clip.id ? Palette.mint : .secondary).contentTransition(.symbolEffect(.replace)).frame(width: 22)
                    Text(verbatim: clip.text.split(whereSeparator: \.isWhitespace).prefix(30).joined(separator: " ")).font(.body).lineLimit(1)
                    Spacer(minLength: 8)
                    Text(clip.at.date, format: .dateTime.hour().minute()).font(.callout.monospacedDigit()).foregroundStyle(.secondary)
                }
                .contentShape(.rect)
            }
            .buttonStyle(.plain)
            .help("Copy again")
            Button("Forget", systemImage: "xmark") { model.forget(clip) }.labelStyle(.iconOnly).buttonStyle(.plain).foregroundStyle(.secondary)
        }
        .frame(height: 27)
    }
}
