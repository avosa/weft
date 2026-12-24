package weft.generated

@Composable
fun Catalogue(
    names: List<String>,
    onPick: (String) -> Unit = {},
) {
    LazyVerticalGrid(
        columns = GridCells.Fixed(4),
        horizontalArrangement = Arrangement.spacedBy(WeftSpace.xs),
        verticalArrangement = Arrangement.spacedBy(WeftSpace.xs),
        modifier = Modifier.fillMaxWidth(),
    ) {
        items(names, key = { it }) { name ->
            Button(
                onClick = { onPick(name) },
                modifier = Modifier.semantics { contentDescription = name },
            ) {
                Text(name, style = WeftType.body, color = WeftColor.ink)
            }
        }
    }
}
