package weft.generated

@Composable
fun Roster(
    names: List<String>,
    total: Double,
    onPick: (String) -> Unit = {},
) {
    var expanded by remember { mutableStateOf(false) }
    Column(
        modifier = Modifier.background(WeftColor.surface),
        verticalArrangement = Arrangement.spacedBy(WeftSpace.sm),
    ) {
        if (total == 0.0) {
            Text("None yet", style = WeftType.body, color = WeftColor.inkMuted)
        } else {
            Text(total, style = WeftType.headline, color = WeftColor.ink)
        }
        LazyColumn {
            items(names, key = { it }) { name ->
                Button(
                    onClick = { onPick(name) },
                    modifier = Modifier.semantics { contentDescription = name },
                ) {
                    Text(name, style = WeftType.body, color = WeftColor.ink)
                }
            }
        }
        Button(
            onClick = { expanded = !expanded },
            modifier = Modifier.semantics { contentDescription = "Toggle" },
        ) {
            Text("More", style = WeftType.body, color = WeftColor.accent)
        }
    }
}
