/**
 * How many characters a word has, and how many names a list holds. Each language spells a count
 * its own way — `.count` in Swift, `.count()` in Kotlin, `.length` in TypeScript — and every
 * reader reads back what its own emitter writes.
 */
@Composable
fun Counting(
    word: String,
    names: List<String>,
    modifier: Modifier = Modifier,
) {
    Column(
        modifier = modifier,
        verticalArrangement = Arrangement.spacedBy(WeftSpace.xs),
    ) {
        if (word.count() != 0) {
            Text(word, style = WeftType.body, color = WeftColor.ink)
        }
        if (names.count() != 0) {
            Text(word, style = WeftType.footnote, color = WeftColor.inkMuted)
        }
    }
}
