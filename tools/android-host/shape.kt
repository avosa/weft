@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.foundation.shape

import androidx.compose.ui.unit.Dp

data class RoundedCornerShape(val corner: Dp)

/** The default shape: square corners, which is what a border takes when no radius is given. */
object RectangleShape
