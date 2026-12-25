package weft.generated

@Composable
fun Moved(
    said: String,
    chosen: Boolean = false,
) {
    AnimatedContent(targetState = chosen, transitionSpec = { fadeIn(tween((WeftDuration.liquid).toInt())) togetherWith fadeOut(tween((WeftDuration.liquid).toInt())) }, label = "motion") { _ ->
        Column() {
            Text(
                said,
                style = WeftType.body,
                color = if (chosen) WeftColor.accent else WeftColor.ink,
            )
        }
    }
}
