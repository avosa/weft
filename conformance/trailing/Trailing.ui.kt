package weft.generated

/**
 * A row with a column of two lines that each push a word to their far edge, and a glyph after
 * the column: the column takes the row's leftover room, and the glyph keeps its own.
 */
@Composable
fun Trailing(name: String, said: String, `when`: String, count: String, tail: String) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(WeftSpace.md, Alignment.CenterHorizontally),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(
            verticalArrangement = Arrangement.spacedBy(WeftSpace.xxs),
            horizontalAlignment = Alignment.Start,
        ) {
            Row(horizontalArrangement = Arrangement.spacedBy(WeftSpace.xs), verticalAlignment = Alignment.CenterVertically) {
                Text(name, style = WeftType.body, color = WeftColor.ink)
                Spacer(Modifier.weight(1f))
                Text(`when`, style = WeftType.footnote, color = WeftColor.ink)
            }
            Row(horizontalArrangement = Arrangement.spacedBy(WeftSpace.xs), verticalAlignment = Alignment.CenterVertically) {
                Text(said, style = WeftType.footnote, color = WeftColor.ink)
                Spacer(Modifier.weight(1f))
                Text(count, style = WeftType.footnote, color = WeftColor.ink)
            }
        }
        Text(tail, style = WeftType.body, color = WeftColor.ink)
    }
}
