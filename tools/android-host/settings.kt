@file:Suppress("unused", "UNUSED_PARAMETER")

package android.provider

/**
 * The slice of the device's own settings Weft reads: how far every transition is scaled, and
 * whether the reader asked for more contrast between a word and its ground.
 */
object Settings {
    object Secure {
        fun getInt(
            resolver: android.content.ContentResolver,
            name: String,
            fallback: Int,
        ): Int = fallback
    }

    object Global {
        const val TRANSITION_ANIMATION_SCALE: String = "transition_animation_scale"

        fun getFloat(
            resolver: android.content.ContentResolver,
            name: String,
            fallback: Float,
        ): Float = fallback
    }
}
