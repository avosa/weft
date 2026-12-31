package weft.generated

/** A picture that opens on one tap and is loved on two: the single waits out the beat a second
 *  tap would land in, so a double never opens. */
@Composable
fun Twice(
    name: String,
    label: String,
    onOpen: () -> Unit = {},
    onLove: () -> Unit = {},
) {
    Button(
        onClick = { onOpen() },
        onDoubleClick = { onLove() },
        modifier = Modifier.semantics { contentDescription = label },
    ) {
        Text(name, style = WeftType.body, color = WeftColor.ink)
    }
}
