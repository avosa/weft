@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.ui.text.style

class TextOverflow private constructor() {
    companion object {
        val Ellipsis = TextOverflow()
        val Clip = TextOverflow()
    }
}
