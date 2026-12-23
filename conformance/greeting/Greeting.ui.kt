package weft.generated

/** A greeting with a title, a detail and one button. */
@Composable
fun Greeting(
    title: String,
    detail: String,
    onOpen: () -> Unit = {},
) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(WeftSpace.lg)
            .background(WeftColor.surface),
        verticalArrangement = Arrangement.spacedBy(WeftSpace.md),
    ) {
        Text("Hello ${title}, welcome", style = WeftType.headline, color = WeftColor.ink)
        Text(detail, style = WeftType.body, color = WeftColor.inkMuted)
        Button(
            onClick = { onOpen() },
            modifier = Modifier.semantics { contentDescription = "Open" },
        ) {
            Text("Open", style = WeftType.headline, color = WeftColor.accent)
        }
    }
}
