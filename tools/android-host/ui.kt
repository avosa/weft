@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.ui

interface Modifier {
    // The real one chains a modifier onto another, which is how a modifier chosen by a condition
    // joins the chain: `.then(if (even) Modifier.fillMaxWidth() else Modifier)`.
    fun then(other: Modifier): Modifier = other

    // What a modifier written as a node extends. A node answers for the element it is on without
    // drawing anything of its own, which is how a control answers past its own edge.
    abstract class Node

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
    val TopStart: Alignment = this
    val TopEnd: Alignment = this
    val TopCenter: Alignment = this
    val CenterStart: Alignment = this
    val CenterEnd: Alignment = this
    val BottomStart: Alignment = this
    val BottomEnd: Alignment = this
    val BottomCenter: Alignment = this
}
