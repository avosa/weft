/** A card with a hairline in the same shape its corners have. */
@Composable
fun Bordered(title: String) {
    Column(
        modifier = Modifier
            .padding(WeftSpace.md)
            .background(WeftColor.surface)
            .clip(RoundedCornerShape(WeftRadius.lg))
            .border(1.dp, WeftColor.border),
        verticalArrangement = Arrangement.spacedBy(WeftSpace.sm),
    ) {
        Text(title, style = WeftType.headline, color = WeftColor.ink)
    }
}
