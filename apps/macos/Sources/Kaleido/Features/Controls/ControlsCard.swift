import KaleidoCore
import SwiftUI

/// Volume and the switches people reach for the most.
struct ControlsCard: View {
    /// Feature state.
    let model: ControlsModel

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            if let volume = model.state.volume {
                HStack(spacing: 12) {
                    Button {
                        Task { await model.run(.mute(on: !model.state.isMuted)) }
                    } label: {
                        Image(systemName: model.state.isMuted ? "speaker.slash.fill" : "speaker.wave.2.fill").font(.body.weight(.semibold))
                            .foregroundStyle(model.state.isMuted ? Palette.ember : .white).contentTransition(.symbolEffect(.replace))
                            .frame(width: 28, height: 28).contentShape(.circle)
                    }
                    .buttonStyle(PressStyle())
                    .accessibilityLabel(model.state.isMuted ? "Unmute" : "Mute")
                    Scrubber(name: "Volume", fraction: volume, color: model.state.isMuted ? .secondary : .white) { level in
                        Task { await model.set(volume: level) }
                    }
                }
            }
            HStack(alignment: .top, spacing: 0) {
                if let isOn = model.state.isWiFiOn {
                    ControlButton(title: "Wi-Fi", symbol: isOn ? "wifi" : "wifi.slash", isOn: isOn) { run(.setWifi(on: !isOn)) }
                }
                ControlButton(title: "Bluetooth", symbol: "dot.radiowaves.left.and.right", isOn: nil) { run(.openBluetooth) }
                if let isMuted = model.state.isMicrophoneMuted {
                    ControlButton(title: "Microphone", symbol: isMuted ? "mic.slash.fill" : "mic.fill", isOn: !isMuted) {
                        run(.muteMicrophone(on: !isMuted))
                    }
                }
                ControlButton(title: "Dark mode", symbol: "circle.lefthalf.filled", isOn: model.state.isDark) {
                    run(.setAppearance(look: model.state.isDark ? .light : .dark))
                }
                ControlButton(title: "Screenshot", symbol: "camera.viewfinder", isOn: nil) { run(.screenshot) }
                ControlButton(title: "Screen off", symbol: "display", isOn: nil) { run(.sleepDisplay) }
            }
            if let problem = model.problem {
                Text(verbatim: problem).font(.callout).foregroundStyle(Palette.ember).fixedSize(horizontal: false, vertical: true)
            }
        }
        .padding(12)
        .background(Palette.card, in: .rect(cornerRadius: Metrics.cardRadius, style: .continuous))
        .onAppear { model.isVisible = true }
        .onDisappear { model.isVisible = false }
        .animation(Motion.content, value: model.state)
        .animation(Motion.content, value: model.problem)
    }

    private func run(_ tool: SystemTool) { Task { await model.run(tool) } }
}

/// A round button with its name below. Without a state it is an action, not a switch.
private struct ControlButton: View {
    let title: LocalizedStringKey
    let symbol: String
    let isOn: Bool?
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            VStack(spacing: 5) {
                Image(systemName: symbol).font(.system(size: 16, weight: .semibold)).foregroundStyle(isOn == true ? .black : .white)
                    .contentTransition(.symbolEffect(.replace)).frame(width: 42, height: 42)
                    .background(isOn == true ? AnyShapeStyle(Palette.sky) : AnyShapeStyle(.white.opacity(0.12)), in: .circle)
                Text(title).font(.caption).foregroundStyle(.secondary).lineLimit(1)
            }
            .frame(maxWidth: .infinity)
            .contentShape(.rect)
        }
        .buttonStyle(PressStyle())
        .accessibilityLabel(title)
        .accessibilityAddTraits(isOn == nil ? [] : .isToggle)
        .accessibilityValue(isOn.map { $0 ? Text("On") : Text("Off") } ?? Text(verbatim: ""))
    }
}
