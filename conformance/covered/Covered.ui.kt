/**
 * A tile with a mark drawn over its corner.
 *
 * An overlay is not a stack: a stack takes the size of the largest thing in it, and an overlay
 * takes the size of what it is drawn over. The difference is a hairline that follows a bubble's
 * edge against one that decides how big the bubble is, and every platform spells it differently —
 * a modifier here, a box that does not grow on Android, a positioned layer in a browser.
 */
@Composable
fun Covered(title: String, markLabel: String, modifier: Modifier = Modifier) {
    Box(contentAlignment = Alignment.TopEnd) {
        Column(
            modifier = modifier
                .padding(WeftSpace.md)
                .background(WeftColor.surface)
                .clip(RoundedCornerShape(WeftRadius.lg)),
            verticalArrangement = Arrangement.spacedBy(WeftSpace.xs),
        ) {
            Text(title, style = WeftType.headline, color = WeftColor.ink)
        }
        Text(markLabel, style = WeftType.footnote, fontWeight = FontWeight.ExtraBold, color = WeftColor.accent)
    }
}
