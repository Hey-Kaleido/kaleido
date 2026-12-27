import KaleidoCore
import KaleidoPorts
import SwiftUI

/// Focus timer on one row, with a draining ring.
struct TimerView: View {
    /// Feature state.
    let model: TimerModel
    private let presets: [UInt32] = [5, 15, 25, 50]

    var body: some View {
        HStack(spacing: 12) {
            TimelineView(.animation(minimumInterval: 1 / 10, paused: !isRunning)) { context in
                let left = secondsLeft(at: context.date)
                HStack(spacing: 12) {
                    ZStack {
                        Circle().stroke(.white.opacity(0.12), lineWidth: 4)
                        Circle()
                            .trim(from: 0, to: total > 0 ? left / total : 0)
                            .stroke(Palette.sun, style: StrokeStyle(lineWidth: 4, lineCap: .round))
                            .rotationEffect(.degrees(-90))
                        Image(systemName: "timer").font(.system(size: 13, weight: .semibold)).foregroundStyle(Palette.sun)
                    }
                    .frame(width: 32, height: 32)
                    VStack(alignment: .leading, spacing: 1) {
                        Text(title).font(.body.weight(.medium)).contentTransition(.interpolate)
                        if model.isOn {
                            Text(clock(left)).font(.callout.monospacedDigit()).foregroundStyle(.secondary)
                                .contentTransition(.numericText(countsDown: true)).animation(.snappy, value: Int(left.rounded(.up)))
                        }
                    }
                }
            }
            Spacer(minLength: 8)
            if model.isOn {
                HStack(spacing: 8) {
                    Button(isRunning ? "Pause" : "Resume", systemImage: isRunning ? "pause.fill" : "play.fill", action: model.toggle)
                        .buttonStyle(.borderedProminent)
                        .tint(Palette.sun)
                    Button("Cancel", action: model.stop).buttonStyle(.bordered)
                }
                .transition(.blurReplace)
            } else {
                HStack(spacing: 6) {
                    ForEach(presets, id: \.self) { minutes in
                        Button("\(minutes) min") { model.start(minutes: minutes) }.buttonStyle(.bordered).monospacedDigit()
                    }
                }
                .transition(.blurReplace)
            }
        }
        .buttonBorderShape(.capsule)
        .animation(Motion.content, value: model.state)
    }

    private var isRunning: Bool { if case .running = model.state { true } else { false } }

    private var title: LocalizedStringKey {
        switch model.state {
        case .off: "Focus"
        case .running: "Focusing"
        case .paused: "Paused"
        }
    }

    private var total: Double {
        switch model.state {
        case .off: 0
        case .running(_, let total), .paused(_, let total): Double(total)
        }
    }

    private func secondsLeft(at date: Date) -> Double {
        switch model.state {
        case .off: 0
        case .running(let end, _): max(0, end.date.timeIntervalSince(date))
        case .paused(let left, _): Double(left)
        }
    }

    private func clock(_ seconds: Double) -> String {
        let whole = Int(seconds.rounded(.up))
        return Duration.seconds(whole).formatted(.time(pattern: whole >= 3600 ? .hourMinuteSecond : .minuteSecond))
    }
}
