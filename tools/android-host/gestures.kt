// Stand-ins for the gestures a generated component reads: enough to compile, nothing to run.
package androidx.compose.foundation.gestures

import androidx.compose.ui.input.pointer.PointerInputScope

suspend fun PointerInputScope.detectTapGestures(
    onDoubleTap: (() -> Unit)? = null,
    onLongPress: (() -> Unit)? = null,
    onTap: (() -> Unit)? = null,
) {
}
