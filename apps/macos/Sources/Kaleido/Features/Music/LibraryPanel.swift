import AppKit
import KaleidoCore
import KaleidoPorts
import SwiftUI

/// A search field over covers: what is at hand while it is empty, results while the user types.
struct LibraryPanel: View {
    /// Feature state.
    @Bindable var model: LibraryModel
    @FocusState private var isWriting: Bool
    private static let tile: CGFloat = 84
    private static let row: CGFloat = 48
    private static let mostRows = 4

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            field
            if model.words.isEmpty { shelf.transition(.blurReplace) } else { results.transition(.blurReplace) }
            if let problem = model.problem {
                Text(verbatim: problem).font(.callout).foregroundStyle(Palette.ember).fixedSize(horizontal: false, vertical: true)
                    .transition(.blurReplace)
            }
        }
        .task { await model.reload() }
        .onAppear { if model.isOpen { isWriting = true } }
        .animation(Motion.content, value: model.words.isEmpty)
        .animation(Motion.content, value: model.items)
        .animation(Motion.content, value: model.arriving)
        .animation(Motion.content, value: model.access)
        .animation(Motion.content, value: model.problem)
    }

    private var field: some View {
        HStack(spacing: 8) {
            Image(systemName: "magnifyingglass").foregroundStyle(.secondary)
            TextField("Search, or paste a Spotify link", text: $model.query)
                .textFieldStyle(.plain).focused($isWriting).onSubmit { Task { await model.playFirst() } }
            if !model.query.isEmpty {
                Button("Clear", systemImage: "xmark.circle.fill") { model.query = "" }
                    .labelStyle(.iconOnly).buttonStyle(PressStyle()).foregroundStyle(.secondary)
            }
        }
        .font(.body)
        .padding(.horizontal, 12).frame(height: 36)
        .background(Palette.card, in: .capsule)
    }

    @ViewBuilder private var shelf: some View {
        if !model.items.isEmpty || model.arriving > 0 {
            ScrollView(.horizontal) {
                HStack(alignment: .top, spacing: 12) {
                    ForEach(0..<model.arriving, id: \.self) { _ in
                        VStack(alignment: .leading, spacing: 6) {
                            Shimmer(radius: 12).frame(width: Self.tile, height: Self.tile)
                            Shimmer(radius: 4).frame(width: 56, height: 10)
                        }
                    }
                    ForEach(model.items) { tile($0) }
                }
            }
            .scrollIndicators(.never)
        } else if !canAllow {
            Text("Paste the link of a playlist, an album or a song from Spotify to keep it here.")
                .font(.callout).foregroundStyle(.secondary).frame(maxWidth: .infinity).multilineTextAlignment(.center).padding(.vertical, 12)
        }
        if canAllow {
            AccessRow(
                symbol: "music.note.list", title: "Your Apple Music playlists", reason: "Kaleido opens Music out of sight to read them.",
                denied: model.access == .denied
            ) { Task { await model.allow() } }
        }
    }

    private var canAllow: Bool { model.services.contains(.appleMusic) && model.access != .granted }

    private func tile(_ item: Playable) -> some View {
        Button {
            Task { await model.play(item) }
        } label: {
            VStack(alignment: .leading, spacing: 6) {
                ItemCover(model: model, item: item, size: Self.tile)
                Text(verbatim: item.title).font(.callout.weight(.medium)).lineLimit(1).frame(width: Self.tile, alignment: .leading)
            }
            .contentShape(.rect)
        }
        .buttonStyle(PressStyle())
        .help(item.title)
        .contextMenu { if case .saved(let music) = item { Button("Remove", systemImage: "trash") { model.remove(music) } } }
    }

    private var results: some View {
        let count = model.items.count + model.services.count
        return ScrollView {
            VStack(spacing: 0) {
                ForEach(model.items) { item in
                    ResultRow(isFirst: item == model.items.first) {
                        Task { await model.play(item) }
                    } label: {
                        ItemCover(model: model, item: item, size: 34)
                        VStack(alignment: .leading, spacing: 1) {
                            Text(verbatim: item.title).font(.body.weight(.medium))
                            subtitle(of: item).font(.callout).foregroundStyle(.secondary)
                        }
                    }
                }
                ForEach(model.services, id: \.self) { service in
                    ResultRow(isFirst: model.items.isEmpty && service == model.services.first) {
                        Task { await model.search(in: service) }
                    } label: {
                        Image(systemName: "arrow.up.forward").foregroundStyle(.secondary).frame(width: 34, height: 34)
                        Text("Search in \(LibraryModel.name(of: service))").font(.body.weight(.medium))
                    }
                }
            }
        }
        .scrollIndicators(.never)
        .frame(height: Self.row * CGFloat(min(count, Self.mostRows)))
    }

    private func subtitle(of item: Playable) -> Text {
        switch item {
        case .saved: Text(verbatim: "Spotify")
        case .library(let item) where item.isPlaylist: Text("Playlist")
        case .library(let item): Text(verbatim: item.artist)
        }
    }
}

/// One result. The first one is marked because Return plays it.
private struct ResultRow<Label: View>: View {
    let isFirst: Bool
    let action: () -> Void
    @ViewBuilder let label: Label
    @State private var isHovered = false

    var body: some View {
        Button(action: action) {
            HStack(spacing: 10) {
                label
                Spacer(minLength: 0)
                if isFirst { Image(systemName: "return").font(.callout).foregroundStyle(.secondary) }
            }
            .lineLimit(1)
            .padding(.horizontal, 8).frame(height: 48)
            .background(isFirst || isHovered ? AnyShapeStyle(Palette.card) : AnyShapeStyle(.clear), in: .rect(cornerRadius: 12, style: .continuous))
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .onHover { isHovered = $0 }
    }
}

/// Picture of an item, with a light that crosses its place while it loads.
private struct ItemCover: View {
    let model: LibraryModel
    let item: Playable
    let size: CGFloat
    @State private var image: NSImage?
    @State private var isLoading = true

    var body: some View {
        ZStack {
            switch item {
            case .saved(let music):
                if let url = URL(string: music.cover) {
                    AsyncImage(url: url, transaction: Transaction(animation: Motion.content)) { phase in
                        switch phase {
                        case .success(let image): image.resizable().aspectRatio(contentMode: .fill).transition(.opacity)
                        case .failure: blank
                        default: Shimmer(radius: radius).transition(.opacity)
                        }
                    }
                } else {
                    blank
                }
            case .library(let entry):
                Group {
                    if let image {
                        Image(nsImage: image).resizable().aspectRatio(contentMode: .fill).transition(.opacity)
                    } else if isLoading {
                        Shimmer(radius: radius).transition(.opacity)
                    } else {
                        blank
                    }
                }
                .task(id: entry.id) {
                    let found = await model.cover(of: entry)
                    withAnimation(Motion.content) { (image, isLoading) = (found, false) }
                }
            }
        }
        .frame(width: size, height: size)
        .clipShape(.rect(cornerRadius: radius, style: .continuous))
        .accessibilityHidden(true)
    }

    private var radius: CGFloat { size > 50 ? 12 : 8 }

    private var blank: some View {
        ZStack {
            Palette.card
            Image(systemName: "music.note").font(.system(size: size * 0.34)).foregroundStyle(Palette.blush)
        }
    }
}
