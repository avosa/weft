/**
 * A word in one of three colours, chosen between in one expression. The choice inside the choice
 * is bracketed, because Swift reads the operator from the right and nothing else does.
 */
@Composable
fun Triple(
    word: String,
    won: Boolean = false,
    chosen: Boolean = false,
    modifier: Modifier = Modifier,
) {
    Text(
        word,
        style = WeftType.body,
        color = if (won) WeftColor.ink else if (chosen) WeftColor.inkMuted else WeftColor.surface,
        modifier = modifier,
    )
}
