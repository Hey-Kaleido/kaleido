import KaleidoCore
import SwiftUI

/// Paints the pieces a model answered with, using only controls of the system.
struct DrawnAnswer: View {
    /// What to paint, in order.
    let pieces: [Piece]
    /// Sends one of the choices as if the user had written it.
    let choose: (String) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            ForEach(Array(pieces.enumerated()), id: \.offset) { _, piece in
                switch piece {
                case .text(let markdown): Text(Self.styled(markdown)).font(.body)
                case .heading(let text): Text(verbatim: text).font(.headline).accessibilityAddTraits(.isHeader)
                case .list(let items, let isNumbered): ListPiece(items: items, isNumbered: isNumbered)
                case .table(let header, let rows): TablePiece(header: header, rows: rows)
                case .bars(let bars): BarsPiece(bars: bars)
                case .choices(let options): ChoicesPiece(options: options, choose: choose)
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .textSelection(.enabled)
    }

    /// Reads the Markdown inside a line.
    static func styled(_ text: String) -> AttributedString {
        (try? AttributedString(markdown: text, options: .init(interpretedSyntax: .inlineOnlyPreservingWhitespace))) ?? AttributedString(text)
    }
}

private struct ListPiece: View {
    let items: [String]
    let isNumbered: Bool

    var body: some View {
        Grid(alignment: .leadingFirstTextBaseline, horizontalSpacing: 10, verticalSpacing: 8) {
            ForEach(Array(items.enumerated()), id: \.offset) { index, item in
                GridRow {
                    Group {
                        if isNumbered { Text(index + 1, format: .number).monospacedDigit().fontWeight(.semibold) } else { Text(verbatim: "•") }
                    }
                    .foregroundStyle(.secondary)
                    .gridColumnAlignment(.trailing)
                    Text(DrawnAnswer.styled(item)).fixedSize(horizontal: false, vertical: true).frame(maxWidth: .infinity, alignment: .leading)
                }
            }
        }
        .font(.body)
    }
}

private struct TablePiece: View {
    let header: [String]
    let rows: [[String]]

    var body: some View {
        Grid(alignment: .leadingFirstTextBaseline, horizontalSpacing: 16, verticalSpacing: 7) {
            GridRow {
                ForEach(Array(header.enumerated()), id: \.offset) { _, name in
                    Text(DrawnAnswer.styled(name)).font(.callout.weight(.medium)).foregroundStyle(.secondary)
                }
            }
            ForEach(Array(rows.enumerated()), id: \.offset) { _, row in
                Divider()
                GridRow {
                    ForEach(Array(row.enumerated()), id: \.offset) { column, cell in
                        Text(DrawnAnswer.styled(cell))
                            .fontWeight(column == 0 ? .medium : .regular)
                            .fixedSize(horizontal: false, vertical: true)
                            .frame(maxWidth: .infinity, alignment: .leading)
                    }
                }
            }
        }
        .font(.body)
    }
}

private struct BarsPiece: View {
    let bars: [Bar]

    var body: some View {
        let longest = max(bars.map(\.amount).max() ?? 0, .leastNonzeroMagnitude)
        Grid(alignment: .leading, horizontalSpacing: 12, verticalSpacing: 10) {
            ForEach(Array(bars.enumerated()), id: \.offset) { _, bar in
                GridRow {
                    Text(verbatim: bar.label).lineLimit(1)
                    GeometryReader { space in
                        Capsule().fill(Palette.sky).frame(width: max(space.size.height, space.size.width * bar.amount / longest))
                    }
                    .frame(height: 8)
                    Text(verbatim: bar.shown).monospacedDigit().foregroundStyle(.secondary).gridColumnAlignment(.trailing)
                }
                .accessibilityElement(children: .combine)
            }
        }
        .font(.body)
    }
}

private struct ChoicesPiece: View {
    let options: [String]
    let choose: (String) -> Void

    var body: some View {
        ViewThatFits(in: .horizontal) {
            HStack(spacing: 8) { buttons }
            VStack(alignment: .leading, spacing: 8) { buttons }
        }
        .buttonStyle(.bordered)
        .buttonBorderShape(.capsule)
        .controlSize(.large)
    }

    private var buttons: some View {
        ForEach(options, id: \.self) { option in
            Button {
                choose(option)
            } label: {
                Text(verbatim: option).lineLimit(1)
            }
        }
    }
}
