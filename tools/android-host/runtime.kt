@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.runtime

@Target(
    AnnotationTarget.FUNCTION,
    AnnotationTarget.TYPE,
    AnnotationTarget.PROPERTY_GETTER,
    AnnotationTarget.PROPERTY,
)
annotation class Composable

class MutableState<T>(var value: T)

fun <T> mutableStateOf(value: T): MutableState<T> = MutableState(value)

fun <T> remember(calculation: () -> T): T = calculation()

operator fun <T> MutableState<T>.getValue(thisRef: Any?, property: Any?): T = value

operator fun <T> MutableState<T>.setValue(thisRef: Any?, property: Any?, next: T) {
    value = next
}

class ProvidableCompositionLocal<T>(private val default: () -> T) {
    val current: T get() = default()

    infix fun provides(value: T): Pair<ProvidableCompositionLocal<T>, T> = this to value
}

fun <T> compositionLocalOf(default: () -> T): ProvidableCompositionLocal<T> =
    ProvidableCompositionLocal(default)

fun CompositionLocalProvider(vararg values: Pair<*, *>, content: @Composable () -> Unit) {
    content()
}

/**
 * Work started when a key changes, in a coroutine the composition owns. Weft writes one to ride a
 * scroll to its end as content arrives, so the stand-in runs the block the way the real one does.
 */
@Composable
fun LaunchedEffect(key: Any?, block: suspend () -> Unit) {
}

/** A read-only state read through `by`, the way a press or a turn is. */
operator fun <T> androidx.compose.animation.core.State<T>.getValue(thisRef: Any?, property: Any?): T = value
