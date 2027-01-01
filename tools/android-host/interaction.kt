@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.foundation.interaction

/** What a control's presses are reported to, which this host never reads. */
class MutableInteractionSource

/** Whether a finger is down on the control this source reports for. */
@androidx.compose.runtime.Composable
fun MutableInteractionSource.collectIsPressedAsState(): androidx.compose.animation.core.State<Boolean> =
    androidx.compose.animation.core.State(false)

/** Whether a keyboard or a remote has the control this source reports for. */
@androidx.compose.runtime.Composable
fun MutableInteractionSource.collectIsFocusedAsState(): androidx.compose.animation.core.State<Boolean> =
    androidx.compose.animation.core.State(false)
