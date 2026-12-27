import KaleidoCore
import SwiftUI

/// Awake sessions and chat presence.
struct PresenceView: View {
    /// Feature state.
    @Bindable var model: PresenceModel
    /// Quick controls, below everything else.
    let controls: ControlsModel
    @State private var editsHours = false

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            HStack(spacing: 14) {
                Button(action: model.toggle) {
                    Image(systemName: model.isAwake ? "sun.max.fill" : "moon.zzz.fill")
                        .font(.system(size: 22, weight: .medium))
                        .contentTransition(.symbolEffect(.replace))
                        .frame(width: 52, height: 52)
                        .background(model.isAwake ? AnyShapeStyle(Palette.sun.gradient) : AnyShapeStyle(Palette.card), in: .circle)
                        .contentShape(.circle)
                }
                .buttonStyle(PressStyle())
                .accessibilityLabel(model.isManual ? "Let the Mac sleep" : "Keep the Mac awake")
                VStack(alignment: .leading, spacing: 2) {
                    Text(model.isAwake ? "Awake" : "Off").font(.title3.weight(.semibold))
                    Text(model.summary).font(.callout).foregroundStyle(.secondary)
                }
                .contentTransition(.interpolate)
                Spacer(minLength: 8)
                if let deadline = model.deadline {
                    Text(timerInterval: .now...max(.now, deadline), countsDown: true)
                        .font(.title2.weight(.medium).monospacedDigit())
                        .foregroundStyle(.secondary)
                        .transition(.blurReplace)
                    Button("+\(Int(model.settings.extendMinutes)) min", action: model.extend).buttonStyle(.bordered).buttonBorderShape(.capsule)
                        .accessibilityLabel("Add \(Int(model.settings.extendMinutes)) minutes")
                }
            }
            GlassSegments(values: model.spans, selection: model.isManual ? model.settings.lastSpan : nil, floating: false, select: model.start) {
                span in
                Text(title(span)).font(.callout.weight(.medium)).monospacedDigit()
            }
            if model.isManual, case .untilMinute = model.settings.lastSpan {
                MinutePicker("Until", minute: Binding(get: { model.settings.untilMinute }, set: model.setUntil)).transition(.blurReplace)
            }
            Card {
                HStack(spacing: 10) {
                    VStack(alignment: .leading, spacing: 2) {
                        Text("My work hours").font(.body)
                        Text(verbatim: model.settings.workHours.summary).font(.callout).foregroundStyle(.secondary).lineLimit(1)
                    }
                    Spacer(minLength: 8)
                    Button(editsHours ? "Done" : "Edit") { editsHours.toggle() }.buttonStyle(.bordered).buttonBorderShape(.capsule)
                    Toggle("My work hours", isOn: $model.settings.workHoursEnabled).labelsHidden().toggleStyle(.switch).tint(Palette.mint)
                }
                if editsHours { WorkdayFields(model: model) }
            }
            ControlsCard(model: controls)
        }
        .animation(Motion.content, value: model.state)
        .animation(Motion.content, value: model.settings.presenceEnabled)
        .animation(Motion.content, value: editsHours)
    }

    private func title(_ span: AwakeSpan) -> String {
        switch span {
        case .indefinite: String(localized: "Always")
        case .minutes(let minutes): Duration.seconds(Int(minutes) * 60).formatted(.units(allowed: [.hours, .minutes], width: .narrow))
        case .untilMinute(let minute): minute.clockTime.formatted(date: .omitted, time: .shortened)
        }
    }
}

/// Shrinks and dims while pressed, like system transport controls.
struct PressStyle: ButtonStyle {
    /// Applies the pressed look.
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .scaleEffect(configuration.isPressed ? 0.86 : 1)
            .opacity(configuration.isPressed ? 0.6 : 1)
            .animation(.spring(response: 0.25, dampingFraction: 0.6), value: configuration.isPressed)
    }
}
