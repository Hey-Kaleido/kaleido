import SwiftUI

/// A name with an information button, for explanations that most people read once.
struct Hinted: View {
    private let name: Text
    private let hint: LocalizedStringKey
    @State private var isOpen = false

    /// Shows a translated name.
    init(_ name: LocalizedStringKey, hint: LocalizedStringKey) { (self.name, self.hint) = (Text(name), hint) }

    /// Shows a name that is the same in every language.
    init(verbatim name: String, hint: LocalizedStringKey) { (self.name, self.hint) = (Text(verbatim: name), hint) }

    var body: some View {
        HStack(spacing: 6) {
            name
            Button {
                isOpen.toggle()
            } label: {
                Image(systemName: "info.circle").foregroundStyle(.secondary).contentShape(.circle)
            }
            .buttonStyle(.plain)
            .accessibilityLabel("More information")
            .popover(isPresented: $isOpen, arrowEdge: .bottom) {
                Text(hint).font(.callout).fixedSize(horizontal: false, vertical: true).frame(width: 260, alignment: .leading).padding(14)
            }
        }
    }
}
