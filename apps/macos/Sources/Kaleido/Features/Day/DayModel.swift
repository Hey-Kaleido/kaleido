import AppKit
import KaleidoCore
import KaleidoPorts
import Observation

/// Today's events and reminders.
@Observable
final class DayModel {
    @ObservationIgnored private let core: KaleidoCore
    @ObservationIgnored private let store: any AgendaStore
    /// Events of today that have not ended.
    private(set) var meetings: [Meeting] = []
    /// The next event with a start time, tomorrow included.
    private(set) var next: Meeting?
    /// Unfinished reminders due today or before.
    private(set) var todos: [Todo] = []
    /// Permission to read the calendar.
    private(set) var calendarAccess = AccessState.notAsked
    /// Permission to read reminders.
    private(set) var reminderAccess = AccessState.notAsked
    /// Reminders playing their completion animation.
    private(set) var completing: Set<String> = []
    /// Reminder that can still be brought back.
    private(set) var lastCompleted: Todo?
    /// Why the last change was not saved.
    private(set) var problem: String?

    /// Reads and writes through `store`; the core decides what is next.
    init(core: KaleidoCore, store: any AgendaStore) {
        self.core = core
        self.store = store
    }

    /// Drops events as they end. Call about once per second.
    func tick() {
        let left = core.remainingMeetings(), upcoming = core.nextMeeting()
        if left != meetings { meetings = left }
        if upcoming != next { next = upcoming }
        let undoable = core.undoableTodo()
        if undoable != lastCompleted { lastCompleted = undoable }
    }

    /// Loads the day and keeps it current until cancelled.
    func watch() async {
        await reload()
        for await _ in store.changes() { await reload() }
    }

    /// Reads permissions, events and reminders again.
    func reload() async {
        let start = Calendar.current.startOfDay(for: .now)
        let tomorrow = Calendar.current.date(byAdding: .day, value: 1, to: start) ?? start
        let horizon = Calendar.current.date(byAdding: .day, value: 2, to: start) ?? tomorrow
        calendarAccess = await store.access(.calendar)
        reminderAccess = await store.access(.reminders)
        core.setMeetings(meetings: await store.meetings(from: start, to: horizon))
        tick()
        todos = await store.openTodos(dueBefore: tomorrow)
    }

    /// Returns true when access exists, asking or opening System Settings if it does not.
    @discardableResult
    func allow(_ kind: AgendaKind) async -> Bool {
        switch await store.access(kind) {
        case .granted: return true
        case .denied:
            SystemSettings.open(kind == .calendar ? .calendars : .reminders)
            return false
        case .notAsked:
            let granted = await SystemPrompt.during { await store.requestAccess(kind) }
            await reload()
            return granted
        }
    }

    /// Saves a reminder.
    func add(todo title: String, due: Date?, hasTime: Bool, repeats: Repeat?) async throws {
        guard await allow(.reminders) else { throw AgendaError.accessDenied(.reminders) }
        try await store.createTodo(title: title, due: due, hasTime: hasTime, repeats: repeats)
        await reload()
    }

    /// Saves an event.
    func add(meeting title: String, start: Date, end: Date, repeats: Repeat?) async throws {
        guard await allow(.calendar) else { throw AgendaError.accessDenied(.calendar) }
        try await store.createMeeting(title: title, start: start, end: end, repeats: repeats)
        await reload()
    }

    /// Completes a reminder and offers to undo it for a few seconds.
    func complete(_ todo: Todo) async {
        completing.insert(todo.id)
        defer { completing.remove(todo.id) }
        guard await mark(todo, done: true) else { return }
        try? await Task.sleep(for: .seconds(0.45))
        core.completeTodo(todo: todo)
        await reload()
    }

    /// Brings back the reminder completed last.
    func undo() async {
        guard let todo = lastCompleted else { return }
        if await mark(todo, done: false) {
            core.undoTodo()
            await reload()
        }
    }

    /// Remembers that the user joined a call from here.
    func joined() { core.recordPiece(kind: .meeting) }

    private func mark(_ todo: Todo, done: Bool) async -> Bool {
        do {
            try await store.setTodo(id: todo.id, done: done)
            problem = nil
            return true
        } catch {
            problem = String(localized: "Reminders did not save the change. Try again.")
            return false
        }
    }
}

/// Opens privacy panes in System Settings.
enum SystemSettings {
    /// Panes Kaleido may send the user to.
    enum Pane: String {
        /// Calendar access.
        case calendars = "Privacy_Calendars"
        /// Reminders access.
        case reminders = "Privacy_Reminders"
        /// Accessibility access.
        case accessibility = "Privacy_Accessibility"
        /// Microphone access.
        case microphone = "Privacy_Microphone"
        /// Camera access.
        case camera = "Privacy_Camera"
        /// Control of other apps.
        case automation = "Privacy_Automation"
    }

    /// Shows one pane.
    static func open(_ pane: Pane) {
        guard let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?\(pane.rawValue)") else { return }
        NSWorkspace.shared.open(url)
    }
}
