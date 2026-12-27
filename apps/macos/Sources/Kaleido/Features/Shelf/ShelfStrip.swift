import AppKit
import SwiftUI

/// Files waiting on the island. Drag one out to use it, or click to open it.
struct ShelfStrip: View {
    /// Feature state.
    let model: ShelfModel

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            if model.files.isEmpty {
                Label("Drop it here", systemImage: "tray.and.arrow.down").font(.body.weight(.medium)).foregroundStyle(.secondary)
                    .frame(maxWidth: .infinity, minHeight: 64)
            } else {
                ScrollView(.horizontal) { HStack(spacing: 6) { ForEach(model.files, id: \.self, content: tile) } }.scrollIndicators(.never)
                HStack {
                    Button("AirDrop", systemImage: "dot.radiowaves.up.forward", action: airDrop)
                    Spacer()
                    Button("Clear", action: model.clear)
                }
                .buttonStyle(.plain).font(.callout).foregroundStyle(.secondary)
            }
        }
        .padding(10)
        .background(Palette.card, in: .rect(cornerRadius: Metrics.cardRadius, style: .continuous))
        .overlay {
            RoundedRectangle(cornerRadius: Metrics.cardRadius, style: .continuous)
                .strokeBorder(Palette.sky, style: StrokeStyle(lineWidth: 1.5, dash: [6, 5])).opacity(model.isTargeted ? 1 : 0)
        }
        .animation(Motion.content, value: model.files)
        .animation(Motion.content, value: model.isTargeted)
    }

    /// Reaches a phone or another Mac without an app of ours on it.
    private func airDrop() { NSSharingService(named: .sendViaAirDrop)?.perform(withItems: model.files) }

    private func tile(_ file: URL) -> some View {
        VStack(spacing: 4) {
            Image(nsImage: NSWorkspace.shared.icon(forFile: file.path)).resizable().frame(width: 36, height: 36)
            Text(verbatim: file.lastPathComponent).font(.caption).lineLimit(1).truncationMode(.middle)
        }
        .frame(width: 84)
        .padding(.vertical, 6)
        .contentShape(.rect)
        .draggable(file)
        .onTapGesture { NSWorkspace.shared.open(file) }
        .contextMenu {
            Button("Show in Finder") { NSWorkspace.shared.activateFileViewerSelecting([file]) }
            Button("Take off the island") { model.remove(file) }
        }
        .help(file.lastPathComponent)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.isButton)
        .accessibilityAction { NSWorkspace.shared.open(file) }
    }
}
