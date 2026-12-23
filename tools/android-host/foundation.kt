@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.foundation

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color

fun Modifier.background(color: Color): Modifier = this

@Composable
fun isSystemInDarkTheme(): Boolean = false

class ScrollState

@Composable
fun rememberScrollState(): ScrollState = ScrollState()

fun Modifier.verticalScroll(state: ScrollState): Modifier = this

class Painter

@Composable
fun Image(
    painter: Painter,
    contentDescription: String?,
    contentScale: Any? = null,
    modifier: Modifier = Modifier,
) {
}
