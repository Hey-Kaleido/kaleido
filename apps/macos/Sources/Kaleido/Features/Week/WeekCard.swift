import SwiftUI

/// The week as a mosaic, ready to share as a picture.
struct WeekCard: View {
    /// Feature state.
    let model: WeekModel

    var body: some View {
        VStack(spacing: 12) {
            HStack {
                Text(model.total == 0 ? "Your week starts here" : "\(model.total) pieces this week").font(.callout.weight(.medium))
                Spacer()
                if model.total > 0 {
                    ShareLink(item: WeekPicture(model: model), preview: SharePreview("My week in Kaleido")) {
                        Label("Share", systemImage: "square.and.arrow.up").labelStyle(.iconOnly).frame(width: 28, height: 28).contentShape(.circle)
                    }
                    .buttonStyle(PressStyle())
                    .foregroundStyle(.secondary)
                    .help("Share the mosaic. It never says what you did.")
                }
            }
            WeekMosaic(days: model.days)
        }
        .padding(12)
        .background(Palette.card, in: .rect(cornerRadius: Metrics.cardRadius, style: .continuous))
    }
}

/// Renders the mosaic only when the user shares it.
private struct WeekPicture: Transferable {
    let model: WeekModel

    static var transferRepresentation: some TransferRepresentation {
        DataRepresentation(exportedContentType: .png) { picture in try await picture.png() }.suggestedFileName("kaleido.png")
    }

    @MainActor private func png() throws -> Data {
        let renderer = ImageRenderer(
            content: VStack(spacing: 56) {
                WeekMosaic(days: model.days, tile: 112)
                HStack(spacing: 14) {
                    KaleidoMark(size: 44)
                    Text(verbatim: "Kaleido").font(.system(size: 36, weight: .semibold))
                }
            }
            .padding(72)
            .frame(width: 1200, height: 675)
            .foregroundStyle(.white)
            .background(.black)
            .environment(\.colorScheme, .dark))
        guard let image = renderer.cgImage, let data = NSBitmapImageRep(cgImage: image).representation(using: .png, properties: [:]) else {
            throw CocoaError(.fileWriteUnknown)
        }
        return data
    }
}
