@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.animation.core

/** How a change moves over time. The host needs its name and nothing behind it. */
open class FiniteAnimationSpec<T>

/** The shape of a change over its length, a fraction in to a fraction out. */
fun interface Easing {
    fun transform(fraction: Float): Float
}

/** A cubic bézier by its two control points, the curve CSS and SwiftUI name the same way. */
class CubicBezierEasing(a: Float, b: Float, c: Float, d: Float) : Easing {
    override fun transform(fraction: Float): Float = fraction
}

val LinearEasing: Easing = Easing { it }

fun <T> tween(
    durationMillis: Int = 0,
    delayMillis: Int = 0,
    easing: Easing = LinearEasing,
): FiniteAnimationSpec<T> = FiniteAnimationSpec()

/** A spring settling at its target, which is what a turn that goes once is made of. */
class SpringSpec<T> : FiniteAnimationSpec<T>()

fun <T> spring(dampingRatio: Float = 1f, stiffness: Float = 1500f): SpringSpec<T> = SpringSpec()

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

/**
 * A value run by hand rather than by a spec, which is what a beat waiting on something becoming
 * true is made of: nothing a spec can say tells becoming true from going false, so the beat is
 * snapped back and run from where it is.
 */
class Animatable<T, V>(initialValue: T) {
    var value: T = initialValue
        private set

    suspend fun snapTo(targetValue: T) {
        value = targetValue
    }

    suspend fun animateTo(targetValue: T, animationSpec: FiniteAnimationSpec<T> = tween()) {
        value = targetValue
    }
}

/** The float an animation runs by hand holds, which is the one Weft writes. */
fun Animatable(initialValue: Float): Animatable<Float, Float> = Animatable<Float, Float>(initialValue)
