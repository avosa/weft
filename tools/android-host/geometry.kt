@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.ui.geometry

/** A point, which a gradient's ends are given as. */
data class Offset(val x: Float, val y: Float) {
    companion object {
        val Zero: Offset = Offset(0f, 0f)
        val Infinite: Offset = Offset(Float.POSITIVE_INFINITY, Float.POSITIVE_INFINITY)
    }
}

/** A width and a height, which a drawn arc is fitted into. */
data class Size(val width: Float, val height: Float)

/** How round a drawn corner is. */
class CornerRadius(val x: Float = 0f, val y: Float = x)
