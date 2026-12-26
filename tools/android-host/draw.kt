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
