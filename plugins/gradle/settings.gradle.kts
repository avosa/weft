rootProject.name = "weft-gradle-plugin"

// The plugin needs the Kotlin DSL's own dependencies, and nothing else.
dependencyResolutionManagement {
    repositories {
        mavenCentral()
        gradlePluginPortal()
    }
}
