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
        .target(name: "KaleidoPorts", dependencies: ["KaleidoCore"], swiftSettings: concurrency),
        .target(
            name: "KaleidoInfrastructure",
            dependencies: ["KaleidoCore", "KaleidoPorts"],
            resources: [.embedInCode("Embedded/now-playing.js")],
            swiftSettings: concurrency
        ),
        .executableTarget(
            name: "Kaleido",
            dependencies: ["KaleidoCore", "KaleidoPorts", "KaleidoInfrastructure"],
            swiftSettings: mainActor
        ),
        .testTarget(name: "KaleidoTests", dependencies: ["Kaleido", "KaleidoCore", "KaleidoInfrastructure", "KaleidoPorts"], exclude: ["Exam"], swiftSettings: mainActor),
    ]
)
