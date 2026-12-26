package weft.generated

/**
 * A word that changes colour, moving quickly for somebody who asked for less movement and
 * settling for everybody else.
 */
@Composable
fun Stillness(
    said: String,
    chosen: Boolean = false,
) {
    AnimatedContent(targetState = chosen, transitionSpec = { fadeIn(tween((if (weftStillPreferred) WeftDuration.quick else WeftDuration.settle).toInt())) togetherWith fadeOut(tween((if (weftStillPreferred) WeftDuration.quick else WeftDuration.settle).toInt())) }, label = "motion") { _ ->
        Column() {
            Text(
                said,
                style = WeftType.body,
                color = if (chosen) WeftColor.accent else WeftColor.ink,
            )
        }
    }
}
