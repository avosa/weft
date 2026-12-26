@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.animation.core

/** How a change moves over time. The host needs its name and nothing behind it. */
class FiniteAnimationSpec<T>

fun <T> tween(durationMillis: Int = 0, delayMillis: Int = 0): FiniteAnimationSpec<T> =
    FiniteAnimationSpec()

/** How a change repeats. Weft writes one that restarts rather than reversing. */
enum class RepeatMode { Restart, Reverse }

/** A spec that never finishes, which is what a value going round is made of. */
class InfiniteRepeatableSpec<T>

fun <T> infiniteRepeatable(
    animation: FiniteAnimationSpec<T>,
    repeatMode: RepeatMode = RepeatMode.Restart,
    initialStartOffset: StartOffset = StartOffset(),
): InfiniteRepeatableSpec<T> = InfiniteRepeatableSpec()

/** A value a transition hands back, read through `value`. */
class State<T>(val value: T)

/** The endless transition a composable keeps while it is drawn. */
class InfiniteTransition

/** Compose reads a turning value off the transition, which is why it is imported by name. */
@androidx.compose.runtime.Composable
fun InfiniteTransition.animateFloat(
    initialValue: Float,
    targetValue: Float,
    animationSpec: InfiniteRepeatableSpec<Float>,
    label: String = "",
): State<Float> = State(initialValue)

@androidx.compose.runtime.Composable
fun rememberInfiniteTransition(label: String = ""): InfiniteTransition = InfiniteTransition()

/** An animation that runs once and settles where it was going. */
@androidx.compose.runtime.Composable
fun animateFloatAsState(
    targetValue: Float,
    animationSpec: FiniteAnimationSpec<Float> = tween(),
    label: String = "",
): State<Float> = State(targetValue)

/** How long a repeating animation waits before its first turn. */
class StartOffset(val offsetMillis: Int = 0)
