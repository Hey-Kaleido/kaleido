import SwiftUI

/// The working day in one place: when it is, and whether chat apps see the user as active.
struct WorkdayFields: View {
    /// Feature state.
    @Bindable var model: PresenceModel

    var body: some View {
        if model.settings.workHoursEnabled { WorkHoursFields(hours: $model.settings.workHours) }
        Toggle(isOn: Binding(get: { model.settings.presenceEnabled }, set: model.setPresence)) {
            VStack(alignment: .leading, spacing: 2) {
                Text("Stay active in Teams and Slack").font(.body)
                Text(note).font(.callout).foregroundStyle(.secondary).contentTransition(.interpolate)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .toggleStyle(.switch)
        if model.settings.presenceEnabled, !model.authorized {
            Button("Allow Access…") { SystemSettings.open(.accessibility) }.buttonStyle(.bordered).buttonBorderShape(.capsule)
                .frame(maxWidth: .infinity, alignment: .leading)
        }
    }

    private var note: LocalizedStringKey {
        guard model.settings.presenceEnabled else { return "They may show you as away" }
        if !model.authorized { return "Accessibility access is missing" }
        return model.isAwake ? "You appear available" : "Works while the Mac is kept awake"
    }
}
