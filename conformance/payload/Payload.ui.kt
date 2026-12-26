/**
 * A way out of an account, which says on the way whether to clear what this device kept.
 */
@Composable
fun Payload(
    title: String,
    onLeave: (purgeLocal: Boolean) -> Unit = {},
) {
    Column(
        modifier = Modifier.padding(WeftSpace.lg),
        verticalArrangement = Arrangement.spacedBy(WeftSpace.md),
    ) {
        Text(title, style = WeftType.headline, color = WeftColor.ink)
        Button(
            onClick = { onLeave(true) },
            modifier = Modifier.semantics { contentDescription = "Leave and clear" },
        ) {
            Text("Leave and clear", style = WeftType.body, color = WeftColor.accent)
        }
        Button(
            onClick = { onLeave(false) },
            modifier = Modifier.semantics { contentDescription = "Leave" },
        ) {
            Text("Leave", style = WeftType.body, color = WeftColor.inkMuted)
        }
    }
}
