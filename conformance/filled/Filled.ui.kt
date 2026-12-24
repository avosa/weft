/** A card on the fill that runs between two colours. */
@Composable
fun Filled(title: String, modifier: Modifier = Modifier) {
    Column(
        modifier = modifier
            .padding(WeftSpace.md)
            .background(WeftGradient.money)
            .clip(RoundedCornerShape(WeftRadius.lg)),
        verticalArrangement = Arrangement.spacedBy(WeftSpace.sm),
    ) {
        Text(title, style = WeftType.headline, color = WeftColor.ink)
    }
}
