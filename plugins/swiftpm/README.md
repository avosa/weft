# The SwiftPM plugin

```swift
// Package.swift
dependencies: [
    .package(url: "https://github.com/avosa/weft", from: "1.0.0"),
],
```

```swift
.target(
    name: "App",
    plugins: [.plugin(name: "Weft", package: "weft")]
)
```

The plugin finds `weft.config` by walking up from the package, runs `weft build`, and leaves the
generated Swift where the compiler picks it up. Point `WEFT` at a binary to use that one instead.

Working on Weft itself, or vendoring it, the same plugin comes from the checkout:

```swift
.package(path: "../weft/plugins/swiftpm"),
```
