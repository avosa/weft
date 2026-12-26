# The Gradle plugin

```kotlin
// settings.gradle.kts
pluginManagement {
    repositories {
        gradlePluginPortal()
    }
}
```

```kotlin
// build.gradle.kts
plugins {
    id("dev.weft") version "1.0.0"
}
```

The plugin finds `weft.config` by walking up from the module, runs `weft build` before anything
compiles Kotlin, and declares the generated directory as an output so Gradle caches it. Set
`weft { binary = "..." }` or the `WEFT` variable to choose a binary.

Working on Weft itself, or vendoring it, the same plugin comes from the checkout:

```kotlin
// settings.gradle.kts
includeBuild("../weft/plugins/gradle")
```
