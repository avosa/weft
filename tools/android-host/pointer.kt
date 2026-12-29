@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.ui.input.pointer

import androidx.compose.ui.node.TouchBoundsExpansion
import androidx.compose.ui.unit.IntSize

class PointerEvent

enum class PointerEventPass { Initial, Main, Final }

// A modifier node that sees pointers. The slice Weft writes is the touch bounds it answers over,
// which is how a control reaches a finger's width without being drawn one.
interface PointerInputModifierNode {
    fun onPointerEvent(pointerEvent: PointerEvent, pass: PointerEventPass, bounds: IntSize)

    fun onCancelPointerInput()

    fun interceptOutOfBoundsChildEvents(): Boolean = false

    fun sharePointerInputWithSiblings(): Boolean = false

    val touchBoundsExpansion: TouchBoundsExpansion
        get() = TouchBoundsExpansion.None
}
