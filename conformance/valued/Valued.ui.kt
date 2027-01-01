package weft.generated

/**
 * A dial's own figure, said apart from its name: a reader announcing it says the name once and
 * the value every time it moves, which is why the two are told apart.
 */
@Composable
fun Valued(title: String, reading: String) {
    Column(verticalArrangement = Arrangement.spacedBy(WeftSpace.xs), horizontalAlignment = Alignment.Start) {
        Text(title, style = WeftType.body, color = WeftColor.ink)
        Text(
            reading,
            style = WeftType.footnote,
            color = WeftColor.ink,
            modifier = Modifier.semantics { contentDescription = title; stateDescription = reading },
        )
    }
}
