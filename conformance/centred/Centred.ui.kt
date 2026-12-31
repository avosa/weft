package weft.generated

/**
 * A label held to the whole of its row centres its lines, as a label held to a stated width does;
 * a row's share is a width too.
 */
@Composable
fun Centred(word: String, aside: String) {
    Row(horizontalArrangement = Arrangement.spacedBy(WeftSpace.xs)) {
        Text(word, style = WeftType.body, color = WeftColor.ink, modifier = Modifier.fillMaxWidth())
        Text(aside, style = WeftType.body, color = WeftColor.ink, modifier = Modifier.width(64.dp))
    }
}
