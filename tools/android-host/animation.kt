@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.animation

import androidx.compose.animation.core.FiniteAnimationSpec
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

/**
 * A drawing that moves to the next one when what it is drawn against changes. The real one
 * crossfades; a host that only typechecks needs the shape of the call and nothing behind it.
 */
class ContentTransform

fun fadeIn(animationSpec: FiniteAnimationSpec<Float>? = null): ContentTransform = ContentTransform()

fun fadeOut(animationSpec: FiniteAnimationSpec<Float>? = null): ContentTransform = ContentTransform()

infix fun ContentTransform.togetherWith(other: ContentTransform): ContentTransform = this

@Composable
fun <S> AnimatedContent(
    targetState: S,
    modifier: Modifier = Modifier,
    transitionSpec: (() -> ContentTransform)? = null,
    label: String = "",
    content: @Composable (S) -> Unit,
) {
    content(targetState)
}
