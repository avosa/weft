@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.ui.unit

data class Dp(val value: Float) : Comparable<Dp> {
    override fun compareTo(other: Dp): Int = value.compareTo(other.value)

    // A nudge goes either way, so a length does too.
    operator fun unaryMinus(): Dp = Dp(-value)

    operator fun plus(other: Dp): Dp = Dp(value + other.value)

    operator fun minus(other: Dp): Dp = Dp(value - other.value)

    companion object {
        val Unspecified = Dp(Float.NaN)
    }
}

val Int.dp: Dp get() = Dp(toFloat())
val Double.dp: Dp get() = Dp(toFloat())
val Float.dp: Dp get() = Dp(this)

data class TextUnit(val value: Float)

val Int.sp: TextUnit get() = TextUnit(toFloat())
val Double.sp: TextUnit get() = TextUnit(toFloat())
val Float.sp: TextUnit get() = TextUnit(this)

// How big something is in whole pixels, which is what a pointer's bounds are measured in.
data class IntSize(val width: Int, val height: Int)
