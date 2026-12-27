@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.ui

interface Modifier {
    // The real one chains a modifier onto another, which is how a modifier chosen by a condition
    // joins the chain: `.then(if (even) Modifier.fillMaxWidth() else Modifier)`.
    fun then(other: Modifier): Modifier = other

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
