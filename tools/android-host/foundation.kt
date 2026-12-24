@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.foundation

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp

fun Modifier.background(color: Color): Modifier = this

@Composable
fun isSystemInDarkTheme(): Boolean = false

class ScrollState

@Composable
fun rememberScrollState(): ScrollState = ScrollState()

fun Modifier.verticalScroll(state: ScrollState): Modifier = this

// A control is a box that answers a tap, with no ripple, because no other client has one.
fun Modifier.clickable(
    interactionSource: androidx.compose.foundation.interaction.MutableInteractionSource? = null,
    indication: Any? = null,
    onClick: () -> Unit,
): Modifier = this

class Painter

@Composable
fun Image(
    painter: Painter,
    contentDescription: String?,
    contentScale: Any? = null,
    modifier: Modifier = Modifier,
) {
}

/** A hairline around an element, in the shape its corners have. */
fun Modifier.border(width: Dp, color: Color, shape: Any? = null): Modifier = this
