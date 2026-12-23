// The Gradle plugin. It runs the weft binary before Kotlin compiles, so the generated composables
// are always the ones the sources describe. Nothing from Weft is on the app's classpath: the
// plugin writes Kotlin at build time, and Kotlin is all the app sees.
plugins {
    `kotlin-dsl`
    `java-gradle-plugin`
}

group = "dev.weft"
version = "0.0.0"

gradlePlugin {
    plugins {
        create("weft") {
            id = "dev.weft"
            implementationClass = "weft.WeftPlugin"
            displayName = "Weft"
            description = "Generates Jetpack Compose from shared Weft components."
        }
    }
}
