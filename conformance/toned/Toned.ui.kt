/**
 * A word in the colour a caller asks for, which is the brand colour when nobody asks.
 */
@Composable
fun Toned(
    word: String,
    tone: Color = WeftColor.accent,
    modifier: Modifier = Modifier,
) {
    Text(word, style = WeftType.footnote, color = tone, modifier = modifier)
}
