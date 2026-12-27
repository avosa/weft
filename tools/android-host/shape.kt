@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.foundation.shape

import androidx.compose.ui.unit.Dp

/**
 * Every corner at once, or each end named on its own: a panel rounded where it meets the room and
 * square where it meets the screen names only the two corners it rounds.
 */
data class RoundedCornerShape(
    val corner: Dp = Dp(0f),
    val topStart: Dp = Dp(0f),
    val topEnd: Dp = Dp(0f),
    val bottomStart: Dp = Dp(0f),
    val bottomEnd: Dp = Dp(0f),
)

/** The default shape: square corners, which is what a border takes when no radius is given. */
object RectangleShape
