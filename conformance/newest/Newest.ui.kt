@Composable
fun Newest(
    lines: List<String>,
    modifier: Modifier = Modifier,
) {
    Column(
        modifier = modifier.verticalScroll(weftScroll),
        verticalArrangement = Arrangement.Bottom,
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(WeftSpace.xs)) {
            lines.forEach { line ->
                Text(line, style = WeftType.body, color = WeftColor.ink)
            }
        }
    }
}
