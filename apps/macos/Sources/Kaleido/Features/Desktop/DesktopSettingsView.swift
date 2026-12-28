import KaleidoCore
import SwiftUI
import UniformTypeIdentifiers

/// Says where the widgets are, and chooses the wallpaper.
struct DesktopSettingsView: View {
    /// Feature state.
    let model: DesktopModel
    @State private var isChoosing = false
    @State private var isRejected = false

    private enum Choice: Hashable { case system, lights, file }

    var body: some View {
        Section("Widgets") {
            Label {
                Text("Right-click the desktop, choose Edit Widgets and look for Kaleido. Drag the ones you like, also to Notification Center.")
            } icon: {
                Image(systemName: "widget.small.badge.plus").foregroundStyle(.tint)
            }
        }
        Section {
            Picker(selection: Binding(get: { choice }, set: choose)) {
                Text("The one in macOS").tag(Choice.system)
                Text("Lights").tag(Choice.lights)
                Text("Picture or video").tag(Choice.file)
            } label: {
                Hinted(
                    "Wallpaper",
                    hint:
                        "Movement stops when windows cover it, in Low Power Mode and with Reduce Motion. The wallpaper you have in macOS is not changed."
                )
            }
            if let file {
                LabeledContent {
                    Button("Choose Another…") { isChoosing = true }
                } label: {
                    Text(verbatim: file.lastPathComponent).lineLimit(1).truncationMode(.middle)
                }
            }
            if isRejected { Text("Kaleido cannot show that file.").foregroundStyle(Palette.ember) }
        }
        .fileImporter(isPresented: $isChoosing, allowedContentTypes: [.image, .mpeg4Movie, .quickTimeMovie]) { result in
            guard let url = try? result.get() else { return }
            isRejected = !model.use(file: url)
        }
    }

    private var file: URL? {
        switch model.wallpaper {
        case .system, .lights: nil
        case .picture(let path), .movie(let path): URL(filePath: path)
        }
    }

    private var choice: Choice {
        switch model.wallpaper {
        case .system: .system
        case .lights: .lights
        case .picture, .movie: .file
        }
    }

    private func choose(_ next: Choice) {
        isRejected = false
        switch next {
        case .system: model.wallpaper = .system
        case .lights: model.wallpaper = .lights
        case .file: isChoosing = true
        }
    }
}
