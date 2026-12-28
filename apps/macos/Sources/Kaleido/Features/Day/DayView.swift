import KaleidoCore
import KaleidoPorts
import SwiftUI

/// Today at a glance.
struct DayView: View {
    /// Feature state.
    let model: DayModel
    /// Focus timer.
    let timer: TimerModel
    /// What got done this week.
    let week: WeekModel
    /// What to call the user; may be empty.
    let name: String
    /// Pieces the user keeps.
    let kept: [Module]
    @State private var showsMirror = false

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            HStack {
                VStack(alignment: .leading, spacing: 1) {
                    Text(verbatim: greeting).font(.title2.weight(.semibold))
                    Text(Date.now.formatted(.dateTime.weekday(.wide).day().month(.wide)).capitalizedFirst).foregroundStyle(.secondary)
                }
                Spacer()
                Toggle("Mirror", systemImage: "camera.fill", isOn: $showsMirror)
                    .toggleStyle(.button)
                    .buttonBorderShape(.capsule)
                    .help("Check your camera before a call")
            }
            if showsMirror { MirrorView().transition(.scale(scale: 0.94, anchor: .top).combined(with: .opacity)) }
            if kept.contains(.today) {
                Card { meetings }
                Card { todos }
            }
            if kept.contains(.focus) { Card { TimerView(model: timer) } }
            WeekCard(model: week)
        }
        .animation(Motion.expand, value: showsMirror)
        .animation(Motion.content, value: model.todos)
        .animation(Motion.content, value: model.lastCompleted)
        .animation(Motion.content, value: model.meetings)
    }

    private var greeting: String {
        let hello =
            switch Calendar.current.component(.hour, from: .now) {
            case 5..<12: String(localized: "Good morning")
            case 12..<19: String(localized: "Good afternoon")
            default: String(localized: "Good evening")
            }
        return name.isEmpty ? hello : "\(hello), \(name)"
    }

    @ViewBuilder private var meetings: some View {
        if model.calendarAccess != .granted {
            AccessRow(symbol: "calendar", title: "Calendar", reason: "To let you know about your meetings.", denied: model.calendarAccess == .denied)
            {
                Task { await model.allow(.calendar) }
            }
        } else {
            let list = model.meetings
            if list.isEmpty { note("No more events today") }
            ForEach(list.prefix(3)) { MeetingRow(meeting: $0, joined: model.joined) }
            if list.count > 3 { note("\(list.count - 3) more in Calendar") }
        }
    }

    @ViewBuilder private var todos: some View {
        if model.reminderAccess != .granted {
            AccessRow(
                symbol: "checklist", title: "Reminders", reason: "To save and show what you have to do.", denied: model.reminderAccess == .denied
            ) {
                Task { await model.allow(.reminders) }
            }
        } else {
            if model.todos.isEmpty { note("Nothing due today") }
            ForEach(model.todos.prefix(4)) { todo in
                TodoRow(todo: todo, done: model.completing.contains(todo.id)) { Task { await model.complete(todo) } }
            }
            if let todo = model.lastCompleted {
                HStack {
                    Text("Completed: \(todo.title)").foregroundStyle(.secondary).lineLimit(1)
                    Spacer(minLength: 8)
                    Button("Undo") { Task { await model.undo() } }.buttonStyle(.bordered).buttonBorderShape(.capsule)
                }
                .font(.callout)
                .transition(.blurReplace)
            }
            if let problem = model.problem { Text(problem).font(.callout).foregroundStyle(Palette.ember) }
            if model.todos.count > 4 { note("\(model.todos.count - 4) more in Reminders") }
        }
    }

    private func note(_ text: LocalizedStringKey) -> some View {
        Text(text).font(.callout).foregroundStyle(.secondary).frame(maxWidth: .infinity, alignment: .leading)
    }
}

private struct MeetingRow: View {
    let meeting: Meeting
    let joined: () -> Void
    @Environment(\.openURL) private var openURL

    var body: some View {
        HStack(spacing: 10) {
            Capsule().fill(.blue).frame(width: 4, height: 30)
            VStack(alignment: .leading, spacing: 1) {
                Text(meeting.title).font(.body.weight(.medium)).lineLimit(1)
                Text(time).font(.callout.monospacedDigit()).foregroundStyle(.secondary)
            }
            Spacer(minLength: 8)
            if let url = meeting.joinUrl.flatMap(URL.init(string:)) {
                Button("Join", systemImage: "video.fill") {
                    openURL(url)
                    joined()
                }
                .buttonStyle(.borderedProminent)
                .buttonBorderShape(.capsule)
                .tint(Palette.mint)
            }
        }
    }

    private var time: String {
        meeting.isAllDay
            ? String(localized: "All day") : (meeting.start.date..<max(meeting.start, meeting.end).date).formatted(date: .omitted, time: .shortened)
    }
}

private struct TodoRow: View {
    let todo: Todo
    let done: Bool
    let complete: () -> Void

    var body: some View {
        HStack(spacing: 8) {
            Button(action: complete) {
                Image(systemName: done ? "checkmark.circle.fill" : "circle")
                    .font(.title3)
                    .foregroundStyle(done ? AnyShapeStyle(.blue) : AnyShapeStyle(.secondary))
                    .contentTransition(.symbolEffect(.replace))
                    .symbolEffect(.bounce, value: done)
                    .frame(width: 28, height: 28)
                    .contentShape(.circle)
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Complete \(todo.title)")
            Text(verbatim: todo.title).font(.body).foregroundStyle(done ? .secondary : .primary).lineLimit(1)
            Spacer(minLength: 8)
            if todo.hasTime, let due = todo.due {
                Text(due.date.formatted(date: .omitted, time: .shortened))
                    .font(.callout.monospacedDigit())
                    .foregroundStyle(due.date < .now ? AnyShapeStyle(.red) : AnyShapeStyle(.secondary))
            }
        }
        .disabled(done)
        .animation(Motion.content, value: done)
    }
}

extension String {
    /// Uppercases only the first letter; Spanish dates start in lowercase.
    var capitalizedFirst: String { prefix(1).uppercased() + dropFirst() }
}
