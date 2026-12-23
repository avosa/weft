# The Gradle plugin

```kotlin
// settings.gradle.kts
includeBuild("../weft/plugins/gradle")
```

```kotlin
// build.gradle.kts
plugins {
    id("dev.weft")
}
```

The plugin finds `weft.config` by walking up from the module, runs `weft build` before anything
compiles Kotlin, and declares the generated directory as an output so Gradle caches it. Set
`weft { binary = "..." }` or the `WEFT` variable to choose a binary.
