package weft.generated

/**
 * A title a reader lists and jumps between, and the line under it that it heads.
 */
@Composable
fun Headed(title: String, line: String) {
    Column(verticalArrangement = Arrangement.spacedBy(WeftSpace.xs), horizontalAlignment = Alignment.Start) {
        Text(title, style = WeftType.headline, color = WeftColor.ink, modifier = Modifier.semantics { heading() })
        Text(line, style = WeftType.body, color = WeftColor.ink)
    }
}
