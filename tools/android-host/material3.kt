@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.material3

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextOverflow

@Composable
fun Text(
    text: String,
    style: TextStyle? = null,
    color: Color? = null,
    fontWeight: androidx.compose.ui.text.font.FontWeight? = null,
    textAlign: androidx.compose.ui.text.style.TextAlign? = null,
    lineHeight: androidx.compose.ui.unit.TextUnit? = null,
    letterSpacing: androidx.compose.ui.unit.TextUnit? = null,
    maxLines: Int = Int.MAX_VALUE,
    overflow: TextOverflow? = null,
    modifier: Modifier = Modifier,
) {
}

@Composable
fun Button(onClick: () -> Unit, modifier: Modifier = Modifier, content: @Composable () -> Unit) {
    content()
}

@Composable
fun HorizontalDivider(
    modifier: Modifier = Modifier,
    thickness: androidx.compose.ui.unit.Dp = androidx.compose.ui.unit.Dp(1f),
    color: Color = Color(0),
) {
}
