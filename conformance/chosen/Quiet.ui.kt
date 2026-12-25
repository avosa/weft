package weft.generated

@Composable
fun Quiet(word: String, quiet: Boolean = false) {
    Column {
        Text(
            word,
            style = WeftType.body,
            fontWeight = if (quiet) FontWeight.Normal else FontWeight.SemiBold,
            color = WeftColor.ink,
        )
    }
}
