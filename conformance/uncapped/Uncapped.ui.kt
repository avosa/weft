package weft.generated

/**
 * A panel as tall as its rows, capped at a share of the screen only when it scrolls: the cap is
 * nothing otherwise, which Compose says as a length not specified and the web as no style.
 */
@Composable
fun Uncapped(title: String, screen: Double, scrolls: Boolean = false) {
    Column(
        modifier = Modifier.fillMaxWidth().heightIn(max = if (scrolls) (screen * 0.8).dp else Dp.Unspecified).background(WeftColor.ink),
        verticalArrangement = Arrangement.spacedBy(WeftSpace.sm),
    ) {
        Text(title, style = WeftType.body, color = WeftColor.surface)
    }
}
