import KaleidoCore
import KaleidoPorts
import SwiftUI

/// Focus timer with a draining ring.
struct TimerView: View {
    /// Feature state.
    let model: TimerModel
    private let presets: [UInt32] = [5, 15, 25, 50]

    var body: some View {
        HStack(spacing: 22) {
            TimelineView(.animation(minimumInterval: 1 / 10, paused: !isRunning)) { context in
                let left = secondsLeft(at: context.date)
                ZStack {
                    Circle().stroke(.white.opacity(0.12), lineWidth: 9)
                    Circle()
                        .trim(from: 0, to: total > 0 ? left / total : 0)
                        .stroke(Palette.sun, style: StrokeStyle(lineWidth: 9, lineCap: .round))
                        .rotationEffect(.degrees(-90))
                    Text(clock(left))
                        .font(.system(size: 28, weight: .semibold, design: .rounded).monospacedDigit())
                        .contentTransition(.numericText(countsDown: true))
                        .animation(.snappy, value: Int(left.rounded(.up)))
                }
            }
            .frame(width: 124, height: 124)
            .padding(5)
            VStack(alignment: .leading, spacing: 12) {
                Text(title).font(.title3.weight(.semibold)).contentTransition(.interpolate)
                if model.isOn {
                    HStack(spacing: 8) {
                        Button(isRunning ? "Pause" : "Resume", systemImage: isRunning ? "pause.fill" : "play.fill", action: model.toggle)
                            .buttonStyle(.borderedProminent)
                            .tint(Palette.sun)
                        Button("Cancel", action: model.stop).buttonStyle(.bordered)
                    }
                    .transition(.blurReplace)
                } else {
                    LazyVGrid(columns: [GridItem(.flexible()), GridItem(.flexible())], spacing: 8) {
                        ForEach(presets, id: \.self) { minutes in
                            Button {
                                model.start(minutes: minutes)
                            } label: {
                                Text("\(minutes) min").frame(maxWidth: .infinity)
                            }.buttonStyle(.bordered)
                        }
                    }
                    .transition(.blurReplace)
                }
            }
            .buttonBorderShape(.capsule)
            .controlSize(.large)
        }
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
