package weft.generated

/**
 * A row that says something is on its way: the waiting mark in the accent beside the word for
 * it, a second mark at its own size and in the ink it falls back to, a rule under the row in the
 * separator it falls back to, and another in the colour it is given.
 */
@Composable
fun Waiting(word: String) {
    Column(verticalArrangement = Arrangement.spacedBy(WeftSpace.sm), horizontalAlignment = Alignment.Start) {
        Row(horizontalArrangement = Arrangement.spacedBy(WeftSpace.sm), verticalAlignment = Alignment.CenterVertically) {
            CircularProgressIndicator(color = WeftColor.accent)
            Text(word, style = WeftType.body, color = WeftColor.ink)
        }
        CircularProgressIndicator(modifier = Modifier.width(16.dp).height(16.dp))
        HorizontalDivider()
        HorizontalDivider(color = WeftColor.accent)
    }
}
