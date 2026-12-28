// swift-tools-version: 6.3
import PackageDescription

let package = Package(
    name: "KaleidoVoice",
    platforms: [.macOS("26.0")],
    dependencies: [.package(url: "https://github.com/Blaizzy/mlx-audio-swift.git", exact: "0.2.2")],
    targets: [
        .executableTarget(
            name: "KaleidoVoice",
            dependencies: [
                .product(name: "MLXAudioCore", package: "mlx-audio-swift"),
                .product(name: "MLXAudioTTS", package: "mlx-audio-swift"),
            ]
        )
    ]
)
