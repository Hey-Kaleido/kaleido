import KaleidoCore
import SwiftUI

/// Pending request first, then every running agent.
struct AgentsView: View {
    /// Feature state.
    let model: AgentsModel

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            if let ask = model.asks.first {
                AskView(ask: ask, waiting: model.asks.count - 1, chosen: choices(of: ask)) { model.decide(ask, $0) }
                    .id(ask.id)
                    .transition(.blurReplace)
            } else {
                Text("Agents").font(.title3.weight(.semibold))
                Card { rows }.transition(.blurReplace)
            }
            if model.isDeaf {
                HStack {
                    Text("Kaleido cannot hear your agents. Close any other copy of the app.").font(.callout).foregroundStyle(Palette.ember)
                    Spacer(minLength: 8)
                    Button("Try Again", action: model.start).buttonStyle(.bordered).buttonBorderShape(.capsule)
                }
            }
            if let problem = model.problem { Text(problem).font(.callout).foregroundStyle(Palette.ember) }
        }
        .animation(Motion.expand, value: model.asks.first?.id)
        .animation(Motion.content, value: model.sessions)
        .animation(Motion.content, value: model.codexNeedsTrust)
        .task(id: model.codexNeedsTrust) {
            while model.codexNeedsTrust, !Task.isCancelled {
                model.refresh()
                try? await Task.sleep(for: .seconds(2))
            }
        }
    }

    private func choices(of ask: AgentAsk) -> Binding<[Int: Set<String>]> {
        Binding(get: { model.choices[ask.id] ?? [:] }, set: { model.choices[ask.id] = $0 })
    }

    @ViewBuilder private var rows: some View {
        if model.codexNeedsTrust {
            HStack(spacing: 12) {
                Image(systemName: AgentKind.codex.symbol).font(.title3.weight(.semibold)).foregroundStyle(Palette.ember).frame(width: 28)
                VStack(alignment: .leading, spacing: 2) {
                    Text("Finish connecting Codex").font(.body.weight(.medium))
                    Text("Paste /hooks in Codex and trust the ones from Kaleido.").font(.callout).foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                }
                Spacer(minLength: 8)
                Button("Open Codex", action: model.reviewCodexHooks).buttonStyle(.borderedProminent).tint(Palette.ember)
                    .buttonBorderShape(.capsule).help("Copies /hooks and opens Codex in your terminal")
            }
        }
        ForEach(model.available.filter { !model.connected.contains($0) }, id: \.self) { ConnectionRow(model: model, kind: $0) }
        if model.available.isEmpty {
            Text("No compatible agents are installed on this Mac.").font(.callout).foregroundStyle(.secondary).frame(
                maxWidth: .infinity, alignment: .leading)
        } else if model.sessions.isEmpty, !model.connected.isEmpty {
            Text("No agents running. The sessions you open from now on appear here.").font(.callout).foregroundStyle(.secondary).frame(
                maxWidth: .infinity, alignment: .leading)
        }
        ForEach(model.sessions.prefix(5), id: \.id) { SessionRow(session: $0) }
    }
}

/// Connects one agent, saying which file changes.
struct ConnectionRow: View {
    /// Feature state.
    let model: AgentsModel
    /// Agent to connect.
    let kind: AgentKind
    /// Leaves the explanation behind an information button.
    var isBrief = false

    var body: some View {
        Toggle(isOn: Binding(get: { model.connected.contains(kind) }, set: { model.setConnected(kind, $0) })) {
            HStack(spacing: 12) {
                Image(systemName: kind.symbol).font(isBrief ? .body : .title3.weight(.semibold)).frame(width: isBrief ? 20 : 28)
                if isBrief {
                    Hinted(verbatim: kind.name, hint: note)
                } else {
                    VStack(alignment: .leading, spacing: 2) {
                        Text(verbatim: kind.name).font(.body.weight(.medium))
                        Text(note).font(.callout).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
                    }
                }
                Spacer(minLength: 8)
            }
        }
        .toggleStyle(.switch)
        .tint(isBrief ? nil : Palette.mint)
    }

    private var note: LocalizedStringKey {
        switch kind {
        case .claudeCode: "Adds hooks to ~/.claude/settings.json and keeps a backup."
        case .codex: "Adds hooks to ~/.codex/hooks.json. Then run /hooks in Codex to trust them."
        case .cursor: "Adds hooks to ~/.cursor/hooks.json. Shows progress; Cursor still asks for approval itself."
        case .antigravity: "Adds hooks to ~/.gemini/config/hooks.json. Shows progress; Antigravity still asks for approval itself."
        case .openCode: "Adds a plugin to ~/.config/opencode/plugins. Restart OpenCode to load it."
        }
    }
}

private struct SessionRow: View {
    let session: AgentSession

    var body: some View {
        HStack(spacing: 12) {
            Image(systemName: session.kind.symbol)
                .font(.title3.weight(.semibold))
                .symbolEffect(.pulse, isActive: session.status == .working)
                .frame(width: 28)
            VStack(alignment: .leading, spacing: 1) {
                Text(verbatim: session.name).font(.body.weight(.medium)).lineLimit(1)
                Text(verbatim: line).font(.callout).foregroundStyle(.secondary).lineLimit(1).contentTransition(.interpolate)
            }
            Spacer(minLength: 8)
            Image(systemName: badge.symbol)
                .foregroundStyle(badge.color)
                .contentTransition(.symbolEffect(.replace))
                .symbolEffect(.variableColor.iterative, isActive: session.status == .working)
                .accessibilityLabel(badge.label)
        }
    }

    private var line: String {
        session.title.isEmpty || session.project.isEmpty ? detail : "\(session.project) · \(detail)"
    }

    private var detail: String {
        if !session.detail.isEmpty, session.status != .inTerminal { return session.detail }
        return switch session.status {
        case .idle: String(localized: "Ready")
        case .working: String(localized: "Thinking")
        case .needsYou: String(localized: "Needs you")
        case .inTerminal: String(localized: "Waits for you in the terminal")
        case .finished: String(localized: "Finished")
        case .failed: String(localized: "Stopped by an error")
        }
    }

    private var badge: (symbol: String, color: Color, label: LocalizedStringKey) {
        switch session.status {
        case .idle: ("circle.dotted", .secondary, "Ready")
        case .working: ("ellipsis", .blue, "Working")
        case .needsYou: ("exclamationmark.circle.fill", Palette.ember, "Needs you")
        case .inTerminal: ("terminal.fill", Palette.ember, "Waits for you in the terminal")
        case .finished: ("checkmark.circle.fill", Palette.mint, "Finished")
        case .failed: ("xmark.octagon.fill", .red, "Stopped by an error")
        }
    }
}
