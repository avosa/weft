@Composable
fun Named(
    title: String,
    modifier: Modifier = Modifier,
    mark: @Composable () -> Unit = {},
    trailing: @Composable () -> Unit = {},
) {
    Row(
        modifier = modifier,
        horizontalArrangement = Arrangement.spacedBy(WeftSpace.sm),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        mark()
        Text(title, style = WeftType.headline, color = WeftColor.ink)
        Spacer()
        trailing()
    }
}
