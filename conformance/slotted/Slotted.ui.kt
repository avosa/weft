@Composable
fun Slotted(
    title: String,
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit = {},
) {
    Row(
        modifier = modifier,
        horizontalArrangement = Arrangement.spacedBy(WeftSpace.sm),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(title, style = WeftType.headline, color = WeftColor.ink)
        Spacer()
        Slot()
    }
}
