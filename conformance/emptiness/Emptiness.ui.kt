/**
 * Whether a word has anything in it, and whether a list does. Counting a thing and comparing the
 * count to nothing is asking whether it is empty, which every language spells with a word of its
 * own, so all three read back as the same question rather than as the same arithmetic.
 */
@Composable
fun Emptiness(
    word: String,
    names: List<String>,
    modifier: Modifier = Modifier,
) {
    Column(
        modifier = modifier,
        verticalArrangement = Arrangement.spacedBy(WeftSpace.xs),
    ) {
        if (!word.isEmpty()) {
            Text(word, style = WeftType.body, color = WeftColor.ink)
        }
        if (names.count() == 0) {
            Text(word, style = WeftType.footnote, color = WeftColor.inkMuted)
        }
    }
}
