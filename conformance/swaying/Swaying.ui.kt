package weft.generated

/**
 * The dot that says a call is running: it breathes from full to faint and back, which reads as
 * something live rather than something blinking. Somebody who asked for less movement is given the
 * dot at full, which still says the call is on without anything moving on their screen.
 */
@Composable
fun Swaying() {
    val breath = weftSway(WeftDuration.quick)
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .background(WeftColor.accent)
            .clip(RoundedCornerShape(WeftRadius.pill))
            .alpha((1 - breath * 0.6).toFloat())
            .clearAndSetSemantics {},
    ) {
        Spacer()
    }
}
