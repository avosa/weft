@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.foundation.layout

import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp

object Arrangement {
    class Spaced(val space: Dp)

    fun spacedBy(space: Dp): Spaced = Spaced(space)

    // A scroll that opens on its newest line holds its content at the far end, which Compose says
    // as the second argument of the spacing or as the arrangement itself.
    fun spacedBy(space: Dp, alignment: Alignment): Spaced = Spaced(space)

    val Top: Spaced = Spaced(Dp(0f))
    val Bottom: Spaced = Spaced(Dp(0f))
    val Start: Spaced = Spaced(Dp(0f))
    val End: Spaced = Spaced(Dp(0f))
    val Center: Spaced = Spaced(Dp(0f))
}

fun Modifier.padding(all: Dp): Modifier = this

fun Modifier.padding(horizontal: Dp = Dp(0f), vertical: Dp = Dp(0f)): Modifier = this

fun Modifier.padding(
    start: Dp = Dp(0f),
    top: Dp = Dp(0f),
    end: Dp = Dp(0f),
    bottom: Dp = Dp(0f),
): Modifier = this

fun Modifier.sizeIn(minWidth: Dp = Dp(0f), minHeight: Dp = Dp(0f)): Modifier = this

fun Modifier.size(value: Dp): Modifier = this

fun Modifier.fillMaxWidth(): Modifier = this

fun Modifier.fillMaxWidth(fraction: Float): Modifier = this

fun Modifier.fillMaxHeight(): Modifier = this

fun Modifier.fillMaxHeight(fraction: Float): Modifier = this

fun Modifier.fillMaxSize(): Modifier = this

fun Modifier.width(value: Dp): Modifier = this

fun Modifier.widthIn(max: Dp): Modifier = this

fun Modifier.height(value: Dp): Modifier = this
fun Modifier.wrapContentHeight(align: Any? = null): Modifier = this
fun Modifier.wrapContentWidth(align: Any? = null): Modifier = this

fun Modifier.heightIn(min: Dp = Dp(0f), max: Dp = Dp(Float.MAX_VALUE)): Modifier = this

fun Modifier.aspectRatio(ratio: Float): Modifier = this

// `weight` belongs to the row and column scopes in Compose, not to Modifier at large, which is
// why nothing imports it.
interface ColumnScope {
    fun Modifier.weight(value: Float): Modifier = this
}

interface RowScope {
    fun Modifier.weight(value: Float): Modifier = this
}

interface BoxScope

private object InColumn : ColumnScope

private object InRow : RowScope

private object InBox : BoxScope

@Composable
fun Column(
    modifier: Modifier = Modifier,
    verticalArrangement: Arrangement.Spaced? = null,
    horizontalAlignment: Alignment? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    InColumn.content()
}

@Composable
fun Row(
    modifier: Modifier = Modifier,
    horizontalArrangement: Arrangement.Spaced? = null,
    verticalAlignment: Alignment? = null,
    content: @Composable RowScope.() -> Unit,
) {
    InRow.content()
}

@Composable
fun Box(
    modifier: Modifier = Modifier,
    contentAlignment: Alignment? = null,
    content: @Composable BoxScope.() -> Unit,
) {
    InBox.content()
}

@Composable
fun Spacer(modifier: Modifier = Modifier) {
}

class BoxWithConstraintsScope(val maxWidth: Dp)

@Composable
fun BoxWithConstraints(
    modifier: Modifier = Modifier,
    content: @Composable BoxWithConstraintsScope.() -> Unit,
) {
    BoxWithConstraintsScope(Dp(390f)).content()
}

/**
 * The room the device itself takes at the edges of the screen. The real insets come from the
 * window; a host that only typechecks needs the shape of them and nothing behind it.
 */
class WindowInsets {
    companion object
}

/** The insets a window keeps clear, which is where the device's own furniture sits. */
val WindowInsets.Companion.safeDrawing: WindowInsets get() = WindowInsets()

class WeftPaddingValues {
    fun calculateTopPadding(): Dp = Dp(0f)

    fun calculateBottomPadding(): Dp = Dp(0f)
}

fun WindowInsets.asPaddingValues(): WeftPaddingValues = WeftPaddingValues()

/** How far something sits from where the layout put it. */
fun Modifier.offset(value: Dp = Dp(0f)): Modifier = this

fun Modifier.offset(x: Dp = Dp(0f), y: Dp = Dp(0f)): Modifier = this

/** The opt-in a wrapping row is behind, taken once in the support file. */
@RequiresOptIn
annotation class ExperimentalLayoutApi

/** What a wrapping row's children are laid out in. */
class FlowRowScope

/** A row whose children wrap at its edge. */
@Composable
fun FlowRow(
    modifier: Modifier = Modifier,
    horizontalArrangement: Arrangement.Spaced = Arrangement.Start,
    verticalArrangement: Arrangement.Spaced = Arrangement.Top,
    content: @Composable FlowRowScope.() -> Unit,
) = Unit
