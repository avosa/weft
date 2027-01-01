package weft.generated

/**
 * A word that is one of a set, lit when it is the chosen one, and said to be so.
 */
@Composable
fun Chosen(word: String, on: Boolean = false, onPick: () -> Unit = {}) {
    Button(
        onClick = { onPick() },
        modifier = Modifier.semantics { contentDescription = word; selected = on },
    ) {
        Text(word, style = WeftType.body, color = WeftColor.ink)
    }
}
