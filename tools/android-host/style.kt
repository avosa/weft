@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.ui.text.style

class TextOverflow private constructor() {
    companion object {
        val Ellipsis = TextOverflow()
        val Clip = TextOverflow()
    }
}

/** How a paragraph lines its own lines up, which is not how a box aligns its children. */
class TextAlign private constructor() {
    companion object {
        val Start: TextAlign = TextAlign()
        val End: TextAlign = TextAlign()
        val Center: TextAlign = TextAlign()
        val Justify: TextAlign = TextAlign()
    }
}
