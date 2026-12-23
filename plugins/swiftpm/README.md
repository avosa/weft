# The SwiftPM plugin

```swift
// Package.swift
.package(path: "../weft/plugins/swiftpm"),
```

```swift
.target(
    name: "App",
    plugins: [.plugin(name: "Weft", package: "WeftPlugin")]
)
```

The plugin finds `weft.config` by walking up from the package, runs `weft build`, and leaves the
generated Swift where the compiler picks it up. Point `WEFT` at a binary to use that one instead.
