package weft.generated

/**
 * A seat that is there and cannot be taken: the row still says who is in it, and answers nothing.
 */
@Composable
fun Unreachable(name: String, taken: Boolean, onTake: () -> Unit = {}) {
    Button(
        onClick = { onTake() },
        enabled = !(taken),
        modifier = Modifier
            .semantics { contentDescription = name }
            .alpha(if (taken) 0.5f else 1.0f),
    ) {
        Text(name, style = WeftType.body, color = WeftColor.ink)
    }
}
