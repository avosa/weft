@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.ui.text

import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.TextUnit

data class TextStyle(
    val fontSize: TextUnit,
    val fontWeight: FontWeight? = null,
    val lineHeight: TextUnit? = null,
    val letterSpacing: TextUnit? = null,
)
