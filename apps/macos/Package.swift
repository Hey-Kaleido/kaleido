// swift-tools-version: 6.2
import PackageDescription

let concurrency: [SwiftSetting] = [.enableUpcomingFeature("ApproachableConcurrency")]
let mainActor: [SwiftSetting] = concurrency + [.defaultIsolation(MainActor.self)]

let package = Package(
    name: "Kaleido",
    platforms: [.macOS("26.0")],
    targets: [
        .binaryTarget(name: "KaleidoCoreFFI", path: "Generated/KaleidoCoreFFI.xcframework"),
        .target(name: "KaleidoCore", dependencies: ["KaleidoCoreFFI"], path: "Generated/KaleidoCore",
            linkerSettings: [.linkedFramework("Security"), .linkedFramework("SystemConfiguration"), .linkedFramework("CoreFoundation")]),
        .target(name: "KaleidoBoard", swiftSettings: concurrency),
        .target(name: "KaleidoPorts", dependencies: ["KaleidoBoard", "KaleidoCore"], swiftSettings: concurrency),
        .target(
            name: "KaleidoInfrastructure",
            dependencies: ["KaleidoBoard", "KaleidoCore", "KaleidoPorts"],
            resources: [.embedInCode("Embedded/now-playing.js")],
            swiftSettings: concurrency
        ),
        .executableTarget(
            name: "Kaleido",
            dependencies: ["KaleidoBoard", "KaleidoCore", "KaleidoPorts", "KaleidoInfrastructure"],
            swiftSettings: mainActor
        ),
        // An app extension: the system calls it, so it has no main of its own.
        .executableTarget(
            name: "KaleidoWidgets",
            dependencies: ["KaleidoBoard"],
            swiftSettings: concurrency + [.unsafeFlags(["-application-extension"])],
            linkerSettings: [.unsafeFlags(["-Xlinker", "-e", "-Xlinker", "_NSExtensionMain", "-Xlinker", "-application_extension"])]
        ),
        .testTarget(name: "KaleidoTests", dependencies: ["Kaleido", "KaleidoBoard", "KaleidoCore", "KaleidoInfrastructure", "KaleidoPorts"], exclude: ["Exam"], swiftSettings: mainActor),
    ]
)
