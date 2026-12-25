/**
 * A bar that fills a share of what holds it. The share is a width rather than a drawing, so no
 * platform measures anything: each says a fraction of the parent in its own words.
 */
@Composable
fun Shared(
    share: Double,
    label: String,
    modifier: Modifier = Modifier,
) {
    Box(
        modifier = modifier
            .height(8.dp)
            .fillMaxWidth((share).toFloat())
            .background(WeftColor.surface)
            .semantics { contentDescription = label },
    ) {
        Spacer()
    }
}
