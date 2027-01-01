@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.ui.draw

import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp

fun Modifier.alpha(value: Float): Modifier = this

fun Modifier.clip(shape: Any): Modifier = this

fun Modifier.scale(scale: Float): Modifier = this

/**
 * The depth under something. Compose takes how far it spreads as an elevation and tints the two
 * lights it casts with, which is the nearest thing it has to a coloured shadow.
 */
fun Modifier.shadow(
    elevation: Dp,
    shape: Any? = null,
    clip: Boolean = true,
    ambientColor: Color? = null,
    spotColor: Color? = null,
): Modifier = this

/** Turned once and left there, in degrees clockwise. */
fun Modifier.rotate(degrees: Float): Modifier = this

/** What a dashed edge is drawn inside: the scope a modifier draws behind an element with. */
class DrawScope {
    val size: androidx.compose.ui.geometry.Size = androidx.compose.ui.geometry.Size(0f, 0f)

    fun Dp.toPx(): Float = 0f

    fun drawArc(
        color: Color,
        startAngle: Float,
        sweepAngle: Float,
        useCenter: Boolean,
        topLeft: androidx.compose.ui.geometry.Offset = androidx.compose.ui.geometry.Offset.Zero,
        size: androidx.compose.ui.geometry.Size = this.size,
        style: androidx.compose.ui.graphics.drawscope.Stroke =
            androidx.compose.ui.graphics.drawscope.Stroke(),
    ) {
    }

    fun drawRoundRect(
        color: Color,
        cornerRadius: androidx.compose.ui.geometry.CornerRadius =
            androidx.compose.ui.geometry.CornerRadius(0f),
        style: androidx.compose.ui.graphics.drawscope.Stroke =
            androidx.compose.ui.graphics.drawscope.Stroke(),
    ) {
    }
}

fun Modifier.drawBehind(block: DrawScope.() -> Unit): Modifier = this
