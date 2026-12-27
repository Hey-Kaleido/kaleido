import AppKit
import SwiftUI

/// A document that ships inside the app, readable offline.
enum LegalDocument: String, CaseIterable {
    case privacy, security, terms

    /// Name on screen.
    var title: LocalizedStringKey {
        switch self {
        case .privacy: "Privacy"
        case .security: "Security"
        case .terms: "Terms"
        }
    }
}

/// Shows one document.
struct LegalView: View {
    /// What to read.
    let document: LegalDocument

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 10) {
                ForEach(Array(Self.lines(of: document.rawValue).enumerated()), id: \.offset) { _, line in row(line) }
            }
            .textSelection(.enabled)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.horizontal, 28).padding(.bottom, 20)
        }
    }

    @ViewBuilder private func row(_ line: String) -> some View {
        if line.hasPrefix("## ") {
            Text(verbatim: String(line.dropFirst(3))).font(.headline).padding(.top, 10).accessibilityAddTraits(.isHeader)
        } else if line.hasPrefix("# ") {
            Text(verbatim: String(line.dropFirst(2))).font(.title2.weight(.semibold)).accessibilityAddTraits(.isHeader)
        } else if line.hasPrefix("- ") {
            HStack(alignment: .firstTextBaseline, spacing: 8) {
                Text(verbatim: "•").accessibilityHidden(true)
                Text(inline(String(line.dropFirst(2))))
            }
        } else {
            Text(inline(line))
        }
    }

    private func inline(_ text: String) -> AttributedString { (try? AttributedString(markdown: text)) ?? AttributedString(text) }

    /// Opens a license in TextEdit.
    static func open(_ name: String) {
        guard let folder = Bundle.main.resourceURL?.appending(path: "Legal") else { return }
        let editor = URL(filePath: "/System/Applications/TextEdit.app")
        NSWorkspace.shared.open([folder.appending(path: name)], withApplicationAt: editor, configuration: NSWorkspace.OpenConfiguration())
    }

    private static func lines(of name: String) -> [String] {
        let language = Bundle.main.preferredLocalizations.first?.hasPrefix("es") == true ? "es" : "en"
        guard let file = Bundle.main.url(forResource: "\(name).\(language)", withExtension: "md", subdirectory: "Legal"),
            let text = try? String(contentsOf: file, encoding: .utf8)
        else { return [String(localized: "This document is missing from the app.")] }
        return text.split(separator: "\n").map(String.init)
    }
}
