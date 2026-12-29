/**
 * A card on the fill that runs between two colours, or on a flat one where the caller says so.
 *
 * The choice is the point: a fill that is a gradient on one branch and a colour on another is two
 * types, and every platform has its own way of answering with one of them. Compose reads the
 * colour as the single-stop brush it already is; SwiftUI erases both branches to one style; the
 * browser has no types to reconcile. Without this trio each platform's own compiler was the only
 * thing that would have said so, and only for whichever project happened to write one.
 */
@Composable
fun Filled(title: String, flat: Boolean = false, modifier: Modifier = Modifier) {
    Column(
        modifier = modifier
            .padding(WeftSpace.md)
            .background(if (flat) WeftColor.surface else WeftGradient.money)
            .clip(RoundedCornerShape(WeftRadius.lg)),
        verticalArrangement = Arrangement.spacedBy(WeftSpace.sm),
    ) {
        Text(title, style = WeftType.headline, color = WeftColor.ink)
    }
}
