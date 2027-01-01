@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.foundation

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp

fun Modifier.background(color: Color): Modifier = this

/** What the waiting mark is drawn on: a box whose drawing is the block. */
@Composable
fun Canvas(modifier: Modifier, onDraw: androidx.compose.ui.draw.DrawScope.() -> Unit) = Unit

// A token whose value is a gradient reaches Compose as a Brush rather than a Color.
fun Modifier.background(brush: androidx.compose.ui.graphics.Brush): Modifier = this

@Composable
fun isSystemInDarkTheme(): Boolean = false

class ScrollState {
    val maxValue: Int = 0

    suspend fun scrollTo(value: Int): Float = 0f

    suspend fun animateScrollTo(value: Int): Unit = Unit
}

@Composable
fun rememberScrollState(): ScrollState = ScrollState()

fun Modifier.verticalScroll(state: ScrollState): Modifier = this

fun Modifier.horizontalScroll(state: ScrollState): Modifier = this

// A control is a box that answers a tap, with no ripple, because no other client has one.
fun Modifier.clickable(
    interactionSource: androidx.compose.foundation.interaction.MutableInteractionSource? = null,
    indication: Any? = null,
    // Whether the tap is answered at all. Compose says unreachable on the gesture itself, which is
    // the one place that both stops the tap and tells accessibility.
    enabled: Boolean = true,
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

/** The control can take keyboard or remote focus, reported to its interaction source. */
fun Modifier.focusable(enabled: Boolean = true, interactionSource: androidx.compose.foundation.interaction.MutableInteractionSource? = null): Modifier = this
