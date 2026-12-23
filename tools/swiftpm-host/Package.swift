// swift-tools-version:6.0
// A consumer for the SwiftPM plugin, so `swift build` actually compiles the plugin source. A
// plugin-only package has nothing to build on its own; this is the smallest package that uses it.
import PackageDescription

let package = Package(
    name: "WeftHost",
    // A real app declares its platforms, and the generated SwiftUI is written against the minimum
    // the project's own weft.config names.
    platforms: [.iOS(.v17), .macOS(.v14)],
    dependencies: [
        .package(path: "../../plugins/swiftpm")
    ],
    targets: [
        .target(
            name: "Host",
            plugins: [.plugin(name: "Weft", package: "swiftpm")]
        )
    ]
)
