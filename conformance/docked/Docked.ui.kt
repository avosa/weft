package weft.generated

/**
 * A chip docked above a stage's foot: the height it sits above is a number the caller measured,
 * its edge is a hair or two wide by who it is, its corners round or a pill by its size, and its
 * count fills the chip and centres on both axes.
 */
@Composable
fun Docked(count: String, above: Double = 8.0, loud: Boolean = false, small: Boolean = false) {
    Text(
        count,
        style = WeftType.body,
        color = WeftColor.ink,
        modifier = Modifier
            .fillMaxWidth()
            .fillMaxHeight()
            .clip(RoundedCornerShape(if (small) WeftRadius.pill else 11.dp))
            .border(if (loud) 2.dp else 1.5.dp, WeftColor.ink, RoundedCornerShape(if (small) WeftRadius.pill else 11.dp))
            .padding(bottom = above.dp),
    )
}
