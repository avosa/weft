@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.ui.tooling.preview

@Target(AnnotationTarget.FUNCTION)
annotation class Preview(
    val name: String = "",
    val widthDp: Int = -1,
    val heightDp: Int = -1,
    val showBackground: Boolean = false,
)
