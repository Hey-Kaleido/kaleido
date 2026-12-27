import EventKit
import Foundation
import KaleidoCore
import KaleidoPorts

/// Calendar and Reminders through EventKit.
public actor EventKitAgenda: AgendaStore {
    private var store = EKEventStore()

    /// Creates the adapter without asking for access.
    public init() {}

    /// Current permission, without asking.
    public func access(_ kind: AgendaKind) -> AccessState {
        switch EKEventStore.authorizationStatus(for: kind == .calendar ? .event : .reminder) {
        case .fullAccess: .granted
        case .notDetermined: .notAsked
        default: .denied
        }
    }

    /// Shows the system prompt and returns the answer.
    public func requestAccess(_ kind: AgendaKind) async -> Bool {
        let asker = EKEventStore()
        let granted =
            switch kind {
            case .calendar: try? await asker.requestFullAccessToEvents()
            case .reminders: try? await asker.requestFullAccessToReminders()
            }
        // A store created before the grant keeps returning empty results.
        store = EKEventStore()
        return granted ?? false
    }

    /// Events in a range, earliest first.
    public func meetings(from start: Date, to end: Date) -> [Meeting] {
        guard access(.calendar) == .granted else { return [] }
        return store.events(matching: store.predicateForEvents(withStart: start, end: end, calendars: nil))
            .filter { $0.status != .canceled }
            .sorted { $0.startDate < $1.startDate }
            .map { event in
                Meeting(
                    id: "\(event.calendarItemIdentifier)-\(event.startDate.timeIntervalSince1970)",
                    title: event.title ?? String(localized: "Untitled"),
                    start: event.startDate.timestamp,
                    end: event.endDate.timestamp,
                    isAllDay: event.isAllDay,
                    joinUrl: findCallLink(fields: [event.url?.absoluteString, event.location, event.notes].compactMap(\.self))
                )
            }
    }

    /// Unfinished reminders due before a date, earliest first.
    public func openTodos(dueBefore end: Date) async -> [Todo] {
        guard access(.reminders) == .granted else { return [] }
        let predicate = store.predicateForIncompleteReminders(withDueDateStarting: nil, ending: end, calendars: nil)
        let todos: [Todo] = await withCheckedContinuation { continuation in
            store.fetchReminders(matching: predicate) { reminders in
                continuation.resume(
                    returning: (reminders ?? []).map { item in
                        Todo(
                            id: item.calendarItemIdentifier,
                            title: item.title ?? String(localized: "Untitled"),
                            due: item.dueDateComponents.flatMap(Calendar.current.date(from:))?.timestamp,
                            hasTime: item.dueDateComponents?.hour != nil
                        )
                    })
            }
        }
        return sortTodos(todos: todos.filter { ($0.due ?? 0) < end.timestamp })
    }

    /// Adds an event with a ten-minute alert.
    public func createMeeting(title: String, start: Date, end: Date, repeats: Repeat?) throws {
        guard access(.calendar) == .granted else { throw AgendaError.accessDenied(.calendar) }
        guard let calendar = store.defaultCalendarForNewEvents else { throw AgendaError.noDestination(.calendar) }
        let event = EKEvent(eventStore: store)
        event.title = title
        event.startDate = start
        event.endDate = end
        event.calendar = calendar
        if let repeats { event.addRecurrenceRule(Self.rule(repeats)) }
        event.addAlarm(EKAlarm(relativeOffset: -10 * 60))
        try store.save(event, span: .thisEvent)
    }

    /// Adds a reminder, with an alert when it has a time.
    public func createTodo(title: String, due: Date?, hasTime: Bool, repeats: Repeat?) throws {
        guard access(.reminders) == .granted else { throw AgendaError.accessDenied(.reminders) }
        guard let list = store.defaultCalendarForNewReminders() else { throw AgendaError.noDestination(.reminders) }
        let item = EKReminder(eventStore: store)
        item.title = title
        item.calendar = list
        if let due {
            let parts: Set<Calendar.Component> = hasTime ? [.year, .month, .day, .hour, .minute] : [.year, .month, .day]
            item.dueDateComponents = Calendar.current.dateComponents(parts, from: due)
            if hasTime { item.addAlarm(EKAlarm(absoluteDate: due)) }
            if let repeats { item.addRecurrenceRule(Self.rule(repeats)) }
        }
        try store.save(item, commit: true)
    }

    static func rule(_ repeats: Repeat) -> EKRecurrenceRule {
        switch repeats {
        case .daily: EKRecurrenceRule(recurrenceWith: .daily, interval: 1, end: nil)
        case .days(let days):
            EKRecurrenceRule(
                recurrenceWith: .weekly, interval: 1,
                daysOfTheWeek: days.compactMap { EKWeekday(rawValue: Int($0) % 7 + 1).map { EKRecurrenceDayOfWeek($0) } }, daysOfTheMonth: nil,
                monthsOfTheYear: nil,
                weeksOfTheYear: nil, daysOfTheYear: nil, setPositions: nil, end: nil)
        case .weekly: EKRecurrenceRule(recurrenceWith: .weekly, interval: 1, end: nil)
        case .monthly: EKRecurrenceRule(recurrenceWith: .monthly, interval: 1, end: nil)
        }
    }

    /// Marks a reminder as done, or as pending again.
    public func setTodo(id: String, done: Bool) throws {
        guard let item = store.calendarItem(withIdentifier: id) as? EKReminder else { return }
        item.isCompleted = done
        try store.save(item, commit: true)
    }

    /// Yields on every EventKit change notification.
    public nonisolated func changes() -> AsyncStream<Void> {
        AsyncStream { continuation in
            let task = Task {
                for await _ in NotificationCenter.default.notifications(named: .EKEventStoreChanged).map({ _ in () }) {
                    continuation.yield()
                }
            }
            continuation.onTermination = { _ in task.cancel() }
        }
    }
}
