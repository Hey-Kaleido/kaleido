import KaleidoCore
import SwiftUI

/// Shows exactly what an agent wants to do and collects the answer.
struct AskView: View {
    /// Request on screen.
    let ask: AgentAsk
    /// Requests queued behind this one.
    let waiting: Int
    /// Options chosen so far, by question.
    @Binding var chosen: [Int: Set<String>]
    /// Sends the answer back.
    let decide: (AgentDecision) -> Void

    /// Ignores clicks that were already on their way when the request appeared.
    @State private var armed = false

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack(spacing: 12) {
                Image(systemName: ask.kind.symbol)
                    .font(.title3.weight(.bold))
                    .foregroundStyle(.white)
                    .frame(width: 38, height: 38)
                    .background(Palette.ember, in: .rect(cornerRadius: 10, style: .continuous))
                VStack(alignment: .leading, spacing: 2) {
                    Text(title).font(.headline)
                    Text(verbatim: "\(ask.kind.name) · \(ask.origin)").font(.callout).foregroundStyle(.secondary).lineLimit(1)
                }
                Spacer(minLength: 8)
                if waiting > 0 { Text("\(waiting) more").font(.callout).foregroundStyle(.secondary) }
            }
            if ask.questions.isEmpty { permission } else { questions }
            Button("Answer in the terminal") { decide(.askInTerminal) }
                .buttonStyle(.plain)
                .font(.callout)
                .foregroundStyle(.secondary)
                .frame(maxWidth: .infinity)
        }
        .disabled(!armed)
        .task {
            try? await Task.sleep(for: .seconds(0.6))
            armed = true
        }
    }

    private var title: LocalizedStringKey {
        switch ask.tool {
        case "Bash": "Wants to run a command"
        case "Edit", "Write", "apply_patch": "Wants to change a file"
        case "ExitPlanMode": "Has a plan ready"
        case "AskUserQuestion": "Has a question"
        default: "Wants to use \(ask.tool)"
        }
    }

    @ViewBuilder private var permission: some View {
        ScrollView {
            Text(verbatim: ask.detail)
                .font(.callout.monospaced())
                .textSelection(.enabled)
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(12)
        }
        .frame(maxHeight: 170)
        .fixedSize(horizontal: false, vertical: true)
        .background(Palette.card, in: .rect(cornerRadius: Metrics.cardRadius, style: .continuous))
        HStack(spacing: 8) {
            Button {
                decide(.deny)
            } label: {
                Text("Deny").frame(maxWidth: .infinity)
            }.buttonStyle(.bordered)
            Button {
                decide(.allow)
            } label: {
                Text("Allow Once").frame(maxWidth: .infinity)
            }.buttonStyle(.borderedProminent)
        }
        .buttonBorderShape(.capsule)
        .controlSize(.large)
        if let rule = ask.alwaysRule {
            Button {
                decide(.allowAlways)
            } label: {
                Text("Always allow \(rule)").lineLimit(2).frame(maxWidth: .infinity)
            }
            .buttonStyle(.bordered)
            .buttonBorderShape(.capsule)
            .controlSize(.large)
        }
    }

    @ViewBuilder private var questions: some View {
        ForEach(Array(ask.questions.enumerated()), id: \.offset) { index, question in
            Text(verbatim: question.text).font(.body.weight(.medium)).fixedSize(horizontal: false, vertical: true)
            Card {
                ForEach(question.options, id: \.self) { option in
                    let isOn = chosen[index, default: []].contains(option)
                    Button {
                        choose(option, at: index, many: question.allowsMany)
                    } label: {
                        HStack {
                            Text(verbatim: option).frame(maxWidth: .infinity, alignment: .leading)
                            Image(systemName: isOn ? "checkmark.circle.fill" : "circle")
                                .foregroundStyle(isOn ? AnyShapeStyle(.blue) : AnyShapeStyle(.secondary))
                                .contentTransition(.symbolEffect(.replace))
                        }
                        .contentShape(.rect)
                    }
                    .buttonStyle(.plain)
                    .accessibilityAddTraits(isOn ? .isSelected : [])
                }
            }
        }
        Button {
            decide(.answer(answers: answers))
        } label: {
            Text("Send Answer").frame(maxWidth: .infinity)
        }
        .buttonStyle(.borderedProminent)
        .buttonBorderShape(.capsule)
        .controlSize(.large)
        .disabled(answers.contains(""))
    }

    private var answers: [String] {
        ask.questions.enumerated().map { index, question in
            question.options.filter { chosen[index, default: []].contains($0) }.joined(separator: ", ")
        }
    }

    private func choose(_ option: String, at index: Int, many: Bool) {
        withAnimation(Motion.content) {
            if many { chosen[index, default: []].formSymmetricDifference([option]) } else { chosen[index] = [option] }
        }
    }
}
