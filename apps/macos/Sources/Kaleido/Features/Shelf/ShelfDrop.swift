import SwiftUI
import UniformTypeIdentifiers

/// Follows a file dragged over the island and keeps it when it is dropped.
struct ShelfDrop: DropDelegate {
    /// Feature state.
    let model: ShelfModel
    /// Width of the island now.
    let width: CGFloat
    /// The island received something.
    let landed: () -> Void

    /// Only files stay on the island.
    func validateDrop(info: DropInfo) -> Bool { info.hasItemsConforming(to: [.fileURL]) }

    /// A file arrived over the island.
    func dropEntered(info: DropInfo) {
        follow(info)
        model.isTargeted = true
    }

    /// The pointer moved. The file is remembered, never moved or copied.
    func dropUpdated(info: DropInfo) -> DropProposal? {
        follow(info)
        return DropProposal(operation: .copy)
    }

    /// The file left without being dropped.
    func dropExited(info: DropInfo) { model.isTargeted = false }

    /// Keeps the files.
    func performDrop(info: DropInfo) -> Bool {
        let providers = info.itemProviders(for: [.fileURL])
        model.isTargeted = false
        landed()
        Task {
            var files: [URL] = []
            for provider in providers { if let file = await Self.file(from: provider) { files.append(file) } }
            model.add(files)
        }
        return !providers.isEmpty
    }

    private func follow(_ info: DropInfo) { model.reach = info.location.x - width / 2 }

    private static func file(from provider: NSItemProvider) async -> URL? {
        await withCheckedContinuation { done in _ = provider.loadObject(ofClass: URL.self) { url, _ in done.resume(returning: url) } }
    }
}
