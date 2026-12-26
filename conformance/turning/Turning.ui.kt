package weft.generated

/**
 * The sweep that says a surface is still fetching: a soft band travelling across the block and
 * starting again, so it reads as a gentle pulse rather than a hard line crossing. Somebody who
 * asked for less movement is given the block at rest.
 */
@Composable
fun Turning(corner: WeftCorner = WeftRadius.sm) {
    val phase = weftLoop(WeftDuration.settle)
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .background(WeftColor.surface)
            .alpha((0.4 + phase * 0.3).toFloat())
            .clip(RoundedCornerShape(corner)),
    ) {
        Spacer()
    }
}
