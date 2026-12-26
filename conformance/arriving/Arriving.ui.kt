package weft.generated

/**
 * A mark that pops as it arrives: it settles into place once, the way something landing does, and
 * then stays. A card already on the screen does not pop again. Somebody who asked for less
 * movement is given it already in place.
 */
@Composable
fun Arriving(said: String) {
    val landed = weftOnce(WeftDuration.quick)
    Text(
        said,
        style = WeftType.headline,
        color = WeftColor.accent,
        modifier = Modifier.scale((1 + landed * 0.12).toFloat()),
    )
}
