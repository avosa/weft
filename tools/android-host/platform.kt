@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.ui.platform

import androidx.compose.runtime.ProvidableCompositionLocal
import androidx.compose.runtime.compositionLocalOf

/** The part of a configuration Weft reads: the window's width, in density-independent units. */
class Configuration {
    val screenWidthDp: Int = 0
}

val LocalConfiguration: ProvidableCompositionLocal<Configuration> =
    compositionLocalOf { Configuration() }

/** The part of a context Weft reads: the settings the device answers from. */
class Context {
    val contentResolver: android.content.ContentResolver = android.content.ContentResolver()
}

val LocalContext: ProvidableCompositionLocal<Context> = compositionLocalOf { Context() }
