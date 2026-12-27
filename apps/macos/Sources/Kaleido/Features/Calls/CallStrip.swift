import KaleidoCore
import SwiftUI

/// The current call above every page, with its three controls. Outside a call it does not exist.
struct CallStrip: View {
    /// Feature state.
    let model: CallModel
    /// Call to show.
    let call: Call
    @State private var problem: String?

    var body: some View {
        HStack(spacing: 10) {
            Image(systemName: "headphones").font(.title3).foregroundStyle(Palette.sky)
            VStack(alignment: .leading, spacing: 1) {
                Group { call.channel.isEmpty ? Text("In a call") : Text(verbatim: call.channel) }.font(.body.weight(.medium))
                Group {
                    if let problem {
                        Text(verbatim: problem).foregroundStyle(Palette.ember)
                    } else if call.isDeafened {
                        Text("You hear nobody")
                    } else if call.isMuted {
                        Text("Nobody hears you")
                    } else {
                        Text(verbatim: "Discord")
                    }
                }
                .font(.callout).foregroundStyle(.secondary)
            }
            .lineLimit(1)
            Spacer(minLength: 8)
            control(
                call.isMuted ? "mic.slash.fill" : "mic.fill", call.isMuted ? "Unmute" : "Mute", isOn: call.isMuted, call.isMuted ? .unmute : .mute)
            control(
                call.isDeafened ? "speaker.slash.fill" : "speaker.wave.2.fill", call.isDeafened ? "Hear again" : "Deafen", isOn: call.isDeafened,
                call.isDeafened ? .undeafen : .deafen)
            control("phone.down.fill", "Leave the call", isOn: true, .leave)
        }
        .padding(.leading, 12)
        .padding(.trailing, 8)
        .frame(minHeight: 48)
        .background(Palette.card, in: .rect(cornerRadius: Metrics.cardRadius, style: .continuous))
        .animation(Motion.content, value: call)
        .animation(Motion.content, value: problem)
    }

    private func control(_ symbol: String, _ name: LocalizedStringKey, isOn: Bool, _ action: CallAction) -> some View {
        Button {
            Task { problem = await model.act(action) }
        } label: {
            Image(systemName: symbol).font(.body.weight(.semibold)).foregroundStyle(isOn ? Palette.ember : .white)
                .contentTransition(.symbolEffect(.replace)).frame(width: 34, height: 34).background(Palette.card, in: .circle).contentShape(.circle)
        }
        .buttonStyle(PressStyle())
        .accessibilityLabel(name)
        .help(name)
    }
}
