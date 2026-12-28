import KaleidoBoard
import SwiftUI
import WidgetKit

/// Time and date.
struct ClockWidget: Widget {
    /// The system remembers the kind.
    var body: some WidgetConfiguration {
        StaticConfiguration(
            kind: WidgetName.clock.rawValue,
            provider: BoardProvider(
                moments: { _ in
                    let minute = Calendar.current.dateInterval(of: .minute, for: .now)?.end ?? .now
                    return (0..<120).map { minute + Double($0) * 60 }
                }, repeats: true)
        ) { entry in
            VStack(alignment: .leading, spacing: 0) {
                Text(entry.date, format: .dateTime.weekday(.wide)).font(.callout.weight(.semibold)).foregroundStyle(Palette.ember)
                    .widgetAccentable()
                Text(entry.date, format: .dateTime.day().month(.wide)).font(.callout).foregroundStyle(.secondary)
                Spacer(minLength: 0)
                Text(entry.date, format: .dateTime.hour(.defaultDigits(amPM: .omitted)).minute())
                    .font(.system(size: 46, weight: .semibold)).monospacedDigit().minimumScaleFactor(0.6)
            }
            .lineLimit(1).frame(maxWidth: .infinity, alignment: .leading)
            .board(entry.board)
        }
        .configurationDisplayName("Clock").description("Time and date.").supportedFamilies([.systemSmall])
    }
}

/// Events and reminders.
struct DayWidget: Widget {
    /// The system remembers the kind.
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: WidgetName.day.rawValue, provider: BoardProvider(moments: { $0.day.compactMap(\.ends) })) { entry in
            DayRows(entry: entry).board(entry.board)
        }
        .configurationDisplayName("Today").description("Your next meetings and reminders.")
        .supportedFamilies([.systemSmall, .systemMedium, .systemLarge])
    }
}

private struct DayRows: View {
    let entry: BoardEntry
    @Environment(\.widgetFamily) private var family

    var body: some View {
        let rows = entry.board.day.filter { ($0.ends ?? .distantFuture) > entry.date }
        VStack(alignment: .leading, spacing: 9) {
            Text("Today").font(.callout.weight(.semibold)).foregroundStyle(Palette.ember).widgetAccentable()
            if rows.isEmpty { Text("Nothing left for today.").font(.body).foregroundStyle(.secondary) }
            ForEach(rows.prefix(family == .systemLarge ? 10 : 4), id: \.self) { row in
                HStack(spacing: 9) {
                    Capsule().fill(row.ends == nil ? Palette.ember : Palette.sky).frame(width: 3, height: 15).widgetAccentable()
                    Text(verbatim: row.title).font(.body).lineLimit(1)
                    Spacer(minLength: 0)
                    if family != .systemSmall, let time = row.starts {
                        Text(time, style: .time).font(.callout.monospacedDigit()).foregroundStyle(.secondary)
                    }
                }
            }
            Spacer(minLength: 0)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

/// The weekly mosaic.
struct WeekWidget: Widget {
    /// The system remembers the kind.
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: WidgetName.week.rawValue, provider: BoardProvider()) { entry in
            VStack(alignment: .leading, spacing: 0) {
                Text("Your week").font(.callout.weight(.semibold)).foregroundStyle(Palette.mint).widgetAccentable()
                Spacer(minLength: 8)
                HStack(spacing: 0) {
                    ForEach(entry.board.week, id: \.self) { day in
                        VStack(spacing: 6) {
                            MosaicTile(leaves: day.leaves.map { $0?.color }, isAhead: day.isAhead).frame(width: 34, height: 34)
                            Text(day.date, format: .dateTime.weekday(.narrow)).font(.system(size: 11, weight: day.isToday ? .bold : .medium))
                                .foregroundStyle(day.isToday ? .primary : .secondary)
                        }
                        .frame(maxWidth: .infinity)
                        .accessibilityElement()
                        .accessibilityLabel(Text(day.date, format: .dateTime.weekday(.wide)))
                        .accessibilityValue(Text("\(day.count) pieces"))
                    }
                }
                Spacer(minLength: 0)
            }
            .board(entry.board)
        }
        .configurationDisplayName("Your week").description("What you finished, day by day.").supportedFamilies([.systemMedium])
    }
}
