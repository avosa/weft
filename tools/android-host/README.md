# The Android host stubs

Stand-ins for the slice of Jetpack Compose the generated Kotlin touches, and for the app's own
types. They exist so `tools/verify-android.sh` can prove the generated code compiles with
`kotlinc` alone, on a machine with no Android SDK and no Compose compiler plugin.

Nothing here ships. A real app brings the real Compose, and these files are not generated, not
imported by anything Weft writes, and not part of any output.
