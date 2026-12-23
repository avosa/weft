// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "WeftPlugin",
    products: [
        .plugin(name: "Weft", targets: ["Weft"]),
        .plugin(name: "WeftInstall", targets: ["WeftInstall"])
    ],
    targets: [
        .plugin(
            name: "Weft",
            capability: .buildTool(),
            path: "Sources/WeftPlugin"
        ),
        // Installing reaches the network and writes outside the build, so it is a command a
        // person runs rather than something a build does on its own.
        .plugin(
            name: "WeftInstall",
            capability: .command(
                intent: .custom(
                    verb: "weft-install",
                    description: "Installs the Weft binary this project pins."
                ),
                permissions: [
                    .allowNetworkConnections(
                        scope: .all(ports: [443]),
                        reason: "Downloads the Weft release weft.lock pins."
                    ),
                    .writeToPackageDirectory(
                        reason: "Installs the binary into .local/weft in the package directory."
                    )
                ]
            ),
            path: "Sources/WeftInstall"
        )
    ]
)
