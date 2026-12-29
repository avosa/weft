@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.ui.node

import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp

// A modifier written as a node rather than a wrapper: the element makes it, and updates it in
// place rather than rebuilding the chain.
abstract class ModifierNodeElement<N : Modifier.Node> : Modifier {
    abstract fun create(): N

    abstract fun update(node: N)
}

// How far past its own edge an element answers, on each side.
class TouchBoundsExpansion {
    companion object {
        val None = TouchBoundsExpansion()

        fun Absolute(left: Dp, top: Dp, right: Dp, bottom: Dp) = TouchBoundsExpansion()
    }
}
