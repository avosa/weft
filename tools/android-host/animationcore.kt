@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.animation.core

/** How a change moves over time. The host needs its name and nothing behind it. */
class FiniteAnimationSpec<T>

fun <T> tween(durationMillis: Int = 0): FiniteAnimationSpec<T> = FiniteAnimationSpec()
