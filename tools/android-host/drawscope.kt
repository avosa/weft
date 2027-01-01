@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.ui.graphics.drawscope

/** An outline rather than a fill, drawn at a width and optionally in dashes. */
class Stroke(
    val width: Float = 0f,
    val pathEffect: androidx.compose.ui.graphics.PathEffect? = null,
    val cap: androidx.compose.ui.graphics.StrokeCap = androidx.compose.ui.graphics.StrokeCap.Butt,
)
