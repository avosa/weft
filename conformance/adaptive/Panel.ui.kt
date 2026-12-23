@Composable
fun Panel(
    title: String,
    detail: String,
) {
    Column(
        modifier = Modifier.background(WeftColor.surface),
        verticalArrangement = Arrangement.spacedBy(weftWidth.pick(compact = WeftSpace.sm, expanded = WeftSpace.lg)),
    ) {
        Text(title, style = WeftType.headline, color = WeftColor.ink)
        when (weftWidth) {
            WeftWidthClass.Compact -> {
                Text(detail, style = WeftType.body, color = WeftColor.inkMuted, maxLines = 2)
            }
            WeftWidthClass.Expanded -> {
                Text(detail, style = WeftType.body, color = WeftColor.ink)
            }
        }
    }
}
