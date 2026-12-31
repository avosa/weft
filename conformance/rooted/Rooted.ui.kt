package weft.generated

/**
 * A component whose root asks for nothing of its own: whoever draws it still places it, clips
 * it and grounds it, so the root carries the caller's modifier on every target.
 */
@Composable
fun Rooted(name: String, modifier: Modifier = Modifier) {
    Column(modifier = modifier, verticalArrangement = Arrangement.spacedBy(WeftSpace.xs)) {
        Text(name, style = WeftType.body, color = WeftColor.ink)
    }
}
