@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.ui.graphics

data class Color(val argb: Long)

/** How a stroke ends. The waiting mark's arc ends round. */
enum class StrokeCap { Butt, Round, Square }

/**
 * A gradient. Weft writes one for a token whose value is a gradient, so the stand-in carries the
 * two constructors the emitter uses and nothing more.
 */
open class Brush {
    companion object {
        fun linearGradient(vararg stops: Pair<Float, Color>): Brush = Brush()

        fun linearGradient(
            vararg stops: Pair<Float, Color>,
            start: androidx.compose.ui.geometry.Offset,
            end: androidx.compose.ui.geometry.Offset,
        ): Brush = Brush()

        fun radialGradient(vararg stops: Pair<Float, Color>): Brush = Brush()
    }
}

/** A plain rectangle, which is the shape a shadow takes under something with no corners. */
object RectangleShape

/** How a drawn line is broken up, which is what makes an edge dashed. */
class PathEffect {
    companion object {
        fun dashPathEffect(intervals: FloatArray, phase: Float = 0f): PathEffect = PathEffect()
    }
}

// One flat colour where a fill is asked for, so a colour and a gradient can stand in one place.
class SolidColor(val value: Color) : Brush()
