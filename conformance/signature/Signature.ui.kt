enum class Size { Small, Large }

@Composable
fun Signature(
    title: String,
    count: Double,
    ratio: Double,
    live: Boolean,
    names: List<String>,
    note: String?,
    size: Size,
    compact: Boolean = false,
    onPick: (String, Double) -> Unit = {},
    onClose: () -> Unit = {},
) {
    var expanded by remember { mutableStateOf(false) }
    val total = remember { count + names.size }
    Column(verticalArrangement = Arrangement.spacedBy(WeftSpace.sm)) {
        Text(title, style = WeftType.headline, color = WeftColor.ink)
        if (live) {
            Text(total, style = WeftType.body, color = WeftColor.ink)
        } else if (ratio > 0.5) {
            Text(ratio, style = WeftType.body, color = WeftColor.inkMuted)
        } else {
            Text(note, style = WeftType.body, color = WeftColor.inkMuted)
        }
        Button(
            onClick = { expanded = !expanded },
            modifier = Modifier.semantics { contentDescription = "Toggle" },
        ) {
            Text("More", style = WeftType.body, color = WeftColor.accent)
        }
        Button(
            onClick = { onClose() },
            modifier = Modifier.semantics { contentDescription = "Close" },
        ) {
            Text("Close", style = WeftType.body, color = WeftColor.accent)
        }
    }
}
