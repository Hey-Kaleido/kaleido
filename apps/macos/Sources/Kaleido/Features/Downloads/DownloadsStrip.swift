import KaleidoPorts
import SwiftUI

/// Files on their way, with what is left of each.
struct DownloadsStrip: View {
    /// Feature state.
    let model: DownloadsModel
    private static let most = 3

    var body: some View {
        VStack(spacing: 10) {
            ForEach(model.items.prefix(Self.most), content: row)
            if model.items.count > Self.most {
                Text("\(model.items.count - Self.most) more").font(.callout).foregroundStyle(.secondary)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
        .padding(.leading, 12)
        .padding([.trailing, .vertical], 8)
        .background(Palette.card, in: .rect(cornerRadius: Metrics.cardRadius, style: .continuous))
        .animation(Motion.content, value: model.items.map(\.id))
    }

    private func row(_ item: FileDownload) -> some View {
        HStack(spacing: 10) {
            Image(systemName: "arrow.down.circle.fill").font(.title3).foregroundStyle(Palette.sky).frame(width: 24)
            VStack(alignment: .leading, spacing: 4) {
                HStack {
                    Group { item.name.isEmpty ? Text("Downloading a file") : Text(verbatim: item.name) }
                        .font(.body.weight(.medium)).truncationMode(.middle)
                    Spacer(minLength: 8)
                    note(item).font(.callout.monospacedDigit()).foregroundStyle(.secondary)
                }
                .lineLimit(1)
                ProgressView(value: item.fraction).progressViewStyle(.linear).tint(Palette.sky)
            }
            if item.isCancellable {
                Button {
                    model.cancel(item)
                } label: {
                    Image(systemName: "xmark").font(.callout.weight(.semibold)).foregroundStyle(.secondary).frame(width: 30, height: 30)
                        .contentShape(.circle)
                }
                .buttonStyle(PressStyle())
                .accessibilityLabel("Stop")
                .help("Stop")
            }
        }
        .accessibilityElement(children: .contain)
    }

    private func note(_ item: FileDownload) -> Text {
        if let left = item.secondsLeft, left >= 1 {
            return Text(Duration.seconds(left).formatted(.units(allowed: [.hours, .minutes, .seconds], width: .narrow, maximumUnitCount: 1)))
        }
        return Text(item.fraction.map { $0.formatted(.percent.precision(.fractionLength(0))) } ?? "")
    }
}
