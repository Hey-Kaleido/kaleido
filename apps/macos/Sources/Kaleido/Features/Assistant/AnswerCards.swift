import AppKit
import KaleidoCore
import SwiftUI

/// What the model answered. Stays until the user writes again or closes it.
struct AnswerCard: View {
    /// Markdown.
    let text: String
    /// Whether it is being said out loud.
    let isSpeaking: Bool
    /// Stops the voice.
    let hush: () -> Void
    @State private var height: CGFloat = 0
    private static let tallest: CGFloat = 260

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            ScrollView {
                Text(Self.styled(text)).font(.body).textSelection(.enabled).frame(maxWidth: .infinity, alignment: .leading)
                    .onGeometryChange(for: CGFloat.self, of: \.size.height) { height = $0 }
            }
            .scrollBounceBehavior(.basedOnSize)
            .frame(height: min(height, Self.tallest))
            HStack {
                Button("Copy", systemImage: "doc.on.doc") {
                    NSPasteboard.general.clearContents()
                    NSPasteboard.general.setString(text, forType: .string)
                }
                if isSpeaking {
                    Button(action: hush) { Label("Stop talking", systemImage: "speaker.wave.2.fill").symbolEffect(.variableColor.iterative) }
                        .transition(.blurReplace)
                }
            }
            .buttonStyle(.bordered).buttonBorderShape(.capsule)
        }
        .padding(14)
        .background(Palette.card, in: .rect(cornerRadius: Metrics.cardRadius, style: .continuous))
    }

    private static func styled(_ text: String) -> AttributedString {
        (try? AttributedString(markdown: text, options: .init(interpretedSyntax: .inlineOnlyPreservingWhitespace))) ?? AttributedString(text)
    }
}

/// Ways to answer a request that is not a command, when no model is set up.
struct UnansweredCard: View {
    /// What the user asked.
    let question: String
    /// Agents installed on this Mac.
    let agents: AgentsModel
    @Environment(\.openSettings) private var openSettings
    @AppStorage(SettingsPage.key) private var page = SettingsPage.general

    var body: some View {
        Card {
            row("text.bubble", "Answer here", "Use your Claude Code, your own API key or a model on this Mac.", action: "Set Up") {
                page = .assistant
                NSApp.activate()
                openSettings()
            }
            ForEach(agents.available, id: \.self) { kind in
                row(kind.symbol, "Ask \(kind.name)", "Opens in your terminal with this question.", action: "Open") {
                    agents.open(kind, asking: question)
                }
            }
        }
    }

    private func row(
        _ symbol: String, _ title: LocalizedStringKey, _ note: LocalizedStringKey, action: LocalizedStringKey, perform: @escaping () -> Void
    ) -> some View {
        HStack(spacing: 12) {
            Image(systemName: symbol).font(.title3.weight(.semibold)).frame(width: 28)
            VStack(alignment: .leading, spacing: 2) {
                Text(title).font(.body.weight(.medium))
                Text(note).font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
            }
            Spacer(minLength: 8)
            Button(action, action: perform).buttonStyle(.bordered).buttonBorderShape(.capsule)
        }
    }
}
