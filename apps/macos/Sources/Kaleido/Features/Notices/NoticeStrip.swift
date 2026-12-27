import KaleidoCore
import SwiftUI

/// Pending news above every page. Closing the island does not remove it.
struct NoticeStrip: View {
    /// Feature state.
    let model: NoticesModel
    /// Request to mention while the user is on another page.
    let ask: AgentAsk?
    /// False while the news waits behind the bell.
    let showsNews: Bool
    /// Goes to a page.
    let open: (IslandTab) -> Void
    @State private var showsAll = false

    var body: some View {
        VStack(spacing: 6) {
            if let ask {
                row(
                    symbol: "exclamationmark.circle.fill", color: Palette.ember,
                    text: String(localized: "\(ask.kind.name) needs you · \(ask.title.isEmpty ? ask.project : ask.title)")
                ) {
                    Button("Review") { open(.agents) }.buttonStyle(.borderedProminent).tint(Palette.ember).buttonBorderShape(.capsule)
                }
            }
            ForEach(model.all.prefix(showsNews ? showsAll ? 5 : 1 : 0), id: \.id) { notice in
                row(symbol: notice.symbol, color: notice.color, text: notice.text, detail: notice.detail, at: notice.at.date) {
                    Button {
                        model.dismiss(notice)
                    } label: {
                        Image(systemName: "xmark").font(.caption.bold()).foregroundStyle(.secondary).frame(width: 28, height: 28).contentShape(
                            .circle)
                    }
                    .buttonStyle(PressStyle())
                    .accessibilityLabel("Dismiss")
                }
                .onTapGesture {
                    open(notice.tab)
                    model.dismiss(notice)
                }
                .accessibilityAction { open(notice.tab) }
                .transition(.blurReplace)
            }
            if showsNews, model.all.count > 1 {
                HStack {
                    Button(showsAll ? "Show less" : "\(model.all.count - 1) more") { showsAll.toggle() }
                    Spacer()
                    Button("Dismiss all", action: model.clear)
                }
                .buttonStyle(.plain)
                .font(.callout)
                .foregroundStyle(.secondary)
                .padding(.horizontal, 12)
            }
        }
        .animation(Motion.expand, value: model.all)
        .animation(Motion.expand, value: ask?.id)
        .animation(Motion.expand, value: showsAll)
    }

    private func row(
        symbol: String, color: Color, text: String, detail: String = "", at date: Date? = nil, @ViewBuilder action: () -> some View
    ) -> some View {
        HStack(spacing: 10) {
            Image(systemName: symbol).font(.title3).foregroundStyle(color)
            VStack(alignment: .leading, spacing: 1) {
                Text(verbatim: text).font(.body.weight(.medium))
                if !detail.isEmpty { Text(verbatim: detail).font(.callout).foregroundStyle(.secondary) }
            }
            .lineLimit(1)
            Spacer(minLength: 8)
            if let date { Text(date, format: .dateTime.hour().minute()).font(.callout.monospacedDigit()).foregroundStyle(.secondary) }
            action()
        }
        .padding(.leading, 12)
        .padding(.trailing, 8)
        .frame(minHeight: 44)
        .background(Palette.card, in: .rect(cornerRadius: Metrics.cardRadius, style: .continuous))
        .contentShape(.rect)
    }
}
