package weft.generated

/**
 * A card that changes on the curve the design names, rather than on whatever each platform eases
 * with: the same four numbers reach all three.
 */
@Composable
fun Eased(said: String, shown: Boolean) {
    AnimatedContent(
        targetState = shown,
        transitionSpec = { fadeIn(tween(WeftDuration.quick, easing = WeftCurve.brisk)) togetherWith fadeOut(tween(WeftDuration.quick, easing = WeftCurve.brisk)) },
    ) {
        Column(
            modifier = Modifier.padding(WeftSpace.md).background(WeftColor.surface),
            verticalArrangement = Arrangement.spacedBy(WeftSpace.sm),
        ) {
            Text(said, style = WeftType.body, color = WeftColor.ink)
        }
    }
}
