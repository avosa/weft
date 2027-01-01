package weft.generated

/**
 * A line of words that wraps at the edge of what holds it, like a paragraph: every word keeps
 * its own width and the ones that do not fit take the next line.
 */
@Composable
fun Wrapping(first: String, second: String, third: String) {
    WeftFlow(spacing = WeftSpace.xs) {
        Text(first, style = WeftType.body, color = WeftColor.ink)
        Text(second, style = WeftType.body, color = WeftColor.ink)
        Text(third, style = WeftType.body, color = WeftColor.ink)
    }
}
