package weft.generated

@Composable
fun Listing(label: String, names: List<String> = listOf()) {
    Column(
        modifier = Modifier.semantics { contentDescription = label },
        verticalArrangement = Arrangement.spacedBy(WeftSpace.xs),
    ) {
        names.forEach { name ->
            Text(name, style = WeftType.body, color = WeftColor.ink)
        }
    }
}
