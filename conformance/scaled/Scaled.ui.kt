package weft.generated

/**
 * A word that breathes: it shrinks a little and fades a little and comes back, so a glance reads
 * something live rather than something stuck. Somebody who asked for less movement is given it at
 * its full size.
 */
@Composable
fun Scaled(said: String) {
    val breath = weftSway(WeftDuration.settle)
    Text(
        said,
        style = WeftType.body,
        color = WeftColor.accent,
        modifier = Modifier
            .scale((1 - breath * 0.2).toFloat())
            .alpha((1 - breath * 0.45).toFloat()),
    )
}
