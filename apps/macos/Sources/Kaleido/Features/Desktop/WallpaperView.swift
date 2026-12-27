import AVFoundation
import KaleidoCore
import Observation
import SwiftUI

/// Whether the wallpaper of one screen moves now.
@Observable
final class WallpaperScene {
    /// False while nobody sees it, to save power, or when the user asked for less motion.
    var moves = true
}

/// Covers one screen below the icons.
struct WallpaperView: View {
    /// Motion of this screen.
    let scene: WallpaperScene
    /// The user's choice.
    let desktop: DesktopModel

    var body: some View {
        Group {
            switch desktop.wallpaper {
            case .system: Color.clear
            case .lights: Lights(theme: desktop.theme, moves: scene.moves)
            case .picture(let path):
                if let image = NSImage(contentsOfFile: path) { Color.clear.overlay { Image(nsImage: image).resizable().scaledToFill() }.clipped() }
            case .movie(let path): MovieLayer(file: URL(filePath: path), plays: scene.moves).id(path)
            }
        }
        .ignoresSafeArea()
        .accessibilityHidden(true)
    }
}

/// Slow lights with the color of the theme.
private struct Lights: View {
    let theme: Theme
    let moves: Bool
    /// Slow enough for a dozen frames per second to look smooth.
    private static let frame = 1.0 / 12

    var body: some View {
        let light = theme == .black ? Theme.graphite.tint : theme.tint, glow = light.mix(with: .white, by: 0.18)
        TimelineView(.animation(minimumInterval: Self.frame, paused: !moves)) { context in
            let time = context.date.timeIntervalSinceReferenceDate / 9
            let x = Float(0.5 + 0.28 * sin(time)), y = Float(0.5 + 0.24 * cos(time * 0.8))
            MeshGradient(
                width: 3, height: 3,
                points: [
                    [0, 0], [Float(0.5 + 0.2 * cos(time * 0.6)), 0], [1, 0], [0, Float(0.5 + 0.2 * sin(time * 0.7))], [x, y],
                    [1, Float(0.5 + 0.2 * cos(time * 0.9))], [0, 1], [Float(0.5 + 0.2 * sin(time * 0.5)), 1], [1, 1],
                ],
                colors: [.black, .black, light, light, glow, .black, .black, light, .black])
        }
    }
}

/// A silent video, over and over.
private struct MovieLayer: NSViewRepresentable {
    let file: URL
    let plays: Bool

    final class Player: NSView {
        private let queue = AVQueuePlayer()
        private var looper: AVPlayerLooper?

        init(_ file: URL) {
            super.init(frame: .zero)
            queue.isMuted = true
            queue.preventsDisplaySleepDuringVideoPlayback = false
            looper = AVPlayerLooper(player: queue, templateItem: AVPlayerItem(url: file))
            let layer = AVPlayerLayer(player: queue)
            layer.videoGravity = .resizeAspectFill
            self.layer = layer
            wantsLayer = true
        }

        @available(*, unavailable) required init?(coder: NSCoder) { nil }

        func set(plays: Bool) { plays ? queue.play() : queue.pause() }
    }

    func makeNSView(context: Context) -> Player { Player(file) }
    func updateNSView(_ view: Player, context: Context) { view.set(plays: plays) }
    static func dismantleNSView(_ view: Player, coordinator: ()) { view.set(plays: false) }
}
