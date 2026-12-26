package weft.generated

/**
 * A bar as tall as it is told: the gauge a level is drawn as, where how tall is the level itself
 * rather than a number known when this was written.
 */
@Composable
fun Told(tall: Double) {
    Column(
        modifier = Modifier
            .width(3.dp)
            .height((tall).dp)
            .background(WeftColor.accent)
            .clip(RoundedCornerShape(WeftRadius.pill)),
    ) {
        Spacer()
    }
}
