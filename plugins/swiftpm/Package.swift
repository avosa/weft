// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "WeftPlugin",
    products: [
        .plugin(name: "Weft", targets: ["Weft"])
    ],
    targets: [
        .plugin(
            name: "Weft",
            capability: .buildTool(),
            path: "Sources/WeftPlugin"
        )
    ]
)
