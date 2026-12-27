import KaleidoCore
import SwiftUI

/// The chat of the stream, to read without leaving what one is doing.
struct ChatStrip: View {
    /// Feature state.
    let model: ChatModel
    private static let height: CGFloat = 132

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack(spacing: 8) {
                Image(systemName: "bubble.left.and.text.bubble.right.fill").foregroundStyle(Palette.ember).frame(width: 24)
                Text(verbatim: model.channel).font(.body.weight(.medium)).lineLimit(1)
                Spacer(minLength: 8)
                Button("Hide the chat", systemImage: "xmark") { _ = model.show(false) }
                    .labelStyle(.iconOnly).font(.callout.weight(.semibold)).buttonStyle(PressStyle()).foregroundStyle(.secondary).help(
                        "Hide the chat")
            }
            content.font(.callout).frame(maxWidth: .infinity).frame(height: Self.height)
        }
        .padding(12)
        .background(Palette.card, in: .rect(cornerRadius: Metrics.cardRadius, style: .continuous))
        .animation(Motion.content, value: model.link)
    }

    @ViewBuilder private var content: some View {
        switch model.link {
        case .failed(let reason):
            VStack(spacing: 8) {
                Text(verbatim: reason).foregroundStyle(.secondary)
                Button("Try again", action: model.retry).buttonStyle(.plain).foregroundStyle(Palette.ember)
            }
        case .off, .connecting: if model.messages.isEmpty { ProgressView().controlSize(.small) } else { messages }
        case .on: if model.messages.isEmpty { Text("Nobody has written yet.").foregroundStyle(.secondary) } else { messages }
        }
    }

    private var messages: some View {
        ScrollView {
            LazyVStack(alignment: .leading, spacing: 5) {
                ForEach(model.messages, id: \.id) { message in
                    Text(
                        "\(Text(verbatim: message.author).fontWeight(.semibold).foregroundStyle(Color(rgb: message.color)))  \(Text(verbatim: message.text))"
                    )
                    .fixedSize(horizontal: false, vertical: true).textSelection(.enabled)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .defaultScrollAnchor(.bottom)
        .scrollIndicators(.never)
    }
}

extension Color {
    /// Reads a color written as 0xRRGGBB.
    fileprivate init(rgb: UInt32) {
        self.init(red: Double(rgb >> 16 & 0xFF) / 255, green: Double(rgb >> 8 & 0xFF) / 255, blue: Double(rgb & 0xFF) / 255)
    }
}
