/**
 * A list drawn one row per thing, each row known by the thing's own name rather than by the whole
 * of it. What a row is known by is said on the row and belongs to the loop around it.
 */
@Composable
fun Keyed(
    names: List<String>,
    modifier: Modifier = Modifier,
) {
    LazyColumn(modifier = modifier) {
        items(names, key = { it }) { name ->
            Text(name, style = WeftType.body, color = WeftColor.ink)
        }
    }
}
