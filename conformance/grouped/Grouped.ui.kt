/**
 * Two words that come and go together. A condition holding two things groups them; it does not
 * arrange them, so the row around them stays one row.
 */
@Composable
fun Grouped(
    title: String,
    note: String,
    shown: Boolean = false,
    modifier: Modifier = Modifier,
) {
    Row(
        modifier = modifier,
        horizontalArrangement = Arrangement.spacedBy(WeftSpace.sm),
    ) {
        if (shown) {
            Text(title, style = WeftType.headline, color = WeftColor.ink)
            Text(note, style = WeftType.footnote, color = WeftColor.ink)
        }
    }
}
