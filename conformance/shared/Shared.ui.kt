package weft.generated

/**
 * A ring that leaves and fades, starting a third of the way into its own turn so three of them
 * read as sound going out rather than one ring blinking.
 */
@Composable
fun Shared() {
    val out = weftLoop(WeftDuration.settle, share = 0.33)
    Column(
        modifier = Modifier
            .width(40.dp)
            .height(40.dp)
            .background(WeftColor.accent)
            .clip(RoundedCornerShape(WeftRadius.pill))
            .alpha((1.0 - out).toFloat())
            .scale((1.0 + out * 2.4).toFloat()),
    ) {
        Spacer()
    }
}
