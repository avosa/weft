// Stand-ins for pointer input: the scope a gesture detector runs in, and the modifier that opens it.
package androidx.compose.ui.input.pointer

import androidx.compose.ui.Modifier

class PointerInputScope

fun Modifier.pointerInput(key: Any?, block: suspend PointerInputScope.() -> Unit): Modifier = this
