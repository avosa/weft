@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.ui.unit

data class Dp(val value: Float) : Comparable<Dp> {
    override fun compareTo(other: Dp): Int = value.compareTo(other.value)

    // A nudge goes either way, so a length does too.
    operator fun unaryMinus(): Dp = Dp(-value)

    operator fun plus(other: Dp): Dp = Dp(value + other.value)

    operator fun minus(other: Dp): Dp = Dp(value - other.value)

    // A share of a length is a length, which is how a size worked out from another is written.
    // Compose takes a float and a whole number and nothing else, so neither does this.
    operator fun times(other: Float): Dp = Dp(value * other)

    operator fun times(other: Int): Dp = Dp(value * other)

    operator fun div(other: Float): Dp = Dp(value / other)

    operator fun div(other: Int): Dp = Dp(value / other)

    operator fun div(other: Dp): Float = value / other.value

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
