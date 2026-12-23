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
