import KaleidoCore
import SwiftUI

/// Days and times of the working week.
struct WorkHoursFields: View {
    /// Hours to edit.
    @Binding var hours: WorkHours

    var body: some View {
        LabeledContent("Days") {
            HStack(spacing: 4) {
                ForEach(WorkHours.week, id: \.self) { day in
                    Toggle(Calendar.current.veryShortStandaloneWeekdaySymbols[Int(day % 7)], isOn: works(day))
                        .toggleStyle(.button)
                        .tint(.gray)
                        .accessibilityLabel(Calendar.current.standaloneWeekdaySymbols[Int(day % 7)])
                }
            }
        }
        MinutePicker("From", minute: $hours.startMinute)
        MinutePicker("To", minute: $hours.endMinute)
    }

    private func works(_ day: UInt8) -> Binding<Bool> {
        Binding(
            get: { hours.weekdays.contains(day) },
            set: { on in hours.weekdays = Data(on ? (hours.weekdays + [day]).sorted() : hours.weekdays.filter { $0 != day }) })
    }
}

/// Picks a minute of the day as a clock time.
struct MinutePicker: View {
    private let title: LocalizedStringKey
    @Binding private var minute: UInt16

    /// Shows `title` before the time.
    init(_ title: LocalizedStringKey, minute: Binding<UInt16>) {
        self.title = title
        _minute = minute
    }

    var body: some View {
        DatePicker(
            title,
            selection: Binding(
                get: { minute.clockTime },
                set: { date in
                    let parts = Calendar.current.dateComponents([.hour, .minute], from: date)
                    minute = UInt16((parts.hour ?? 0) * 60 + (parts.minute ?? 0))
                }), displayedComponents: .hourAndMinute)
    }
}

extension UInt16 {
    /// This minute of the day, as a date of today.
    var clockTime: Date { Calendar.current.date(bySettingHour: Int(self) / 60 % 24, minute: Int(self) % 60, second: 0, of: .now) ?? .now }
}

extension WorkHours {
    /// ISO weekdays in the order the user's calendar shows them.
    static var week: [UInt8] {
        let first = Calendar.current.firstWeekday
        return (0..<7).map { UInt8((first + 5 + $0) % 7 + 1) }
    }

    /// Days and times on one line.
    var summary: String {
        let names = Calendar.current.shortStandaloneWeekdaySymbols
        let days = Self.week.filter(weekdays.contains).map { names[Int($0 % 7)] }
        guard !days.isEmpty else { return String(localized: "No days chosen") }
        let clock = Date.FormatStyle.dateTime.hour().minute()
        return days.formatted(.list(type: .and, width: .narrow)) + " · " + startMinute.clockTime.formatted(clock) + " – "
            + endMinute.clockTime.formatted(clock)
    }
}
