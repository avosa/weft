package weft.generated

/**
 * A count and what it counts, read as one thing rather than as two: a reader meeting "12" and
 * "unread" apart has to put them together itself, which is a guess about word order.
 */
@Composable
fun Merged(count: String, said: String) {
    Row(
        horizontalArrangement = Arrangement.spacedBy(WeftSpace.xs),
        verticalAlignment = Alignment.CenterVertically,
        modifier = Modifier.semantics(mergeDescendants = true) { },
    ) {
        Text(count, style = WeftType.body, color = WeftColor.ink)
        Text(said, style = WeftType.footnote, color = WeftColor.ink)
    }
}
