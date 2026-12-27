package weft.generated

/**
 * A box that either shares its row's width evenly or takes only the width of what is inside it:
 * the same box, filling or hugging, which is one width said with a condition.
 */
@Composable
fun Evened(even: Boolean = false) {
    Column(
        modifier = Modifier
            .then(if (even) Modifier.fillMaxWidth() else Modifier)
            .background(WeftColor.surface),
    ) {
        Spacer()
    }
}
