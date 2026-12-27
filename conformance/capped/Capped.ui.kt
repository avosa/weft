package weft.generated

/**
 * A panel that is as tall as what is on it, up to a share of the screen it rises over: a short one
 * hugs its rows and a long one stops at its cap.
 */
@Composable
fun Capped(cap: Double, screen: Double) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(max = (screen * cap).dp)
            .background(WeftColor.ink),
    ) {
        Spacer()
    }
}
