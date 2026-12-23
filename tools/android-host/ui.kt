@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.ui

interface Modifier {
    companion object : Modifier
}

object Alignment {
    val Center: Alignment = this
    val Start: Alignment = this
    val End: Alignment = this
    val Top: Alignment = this
    val Bottom: Alignment = this
    val CenterHorizontally: Alignment = this
    val CenterVertically: Alignment = this
}
