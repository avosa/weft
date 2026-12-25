@Composable
fun Padded(
    said: String,
    modifier: Modifier = Modifier,
) {
    Text(
        said,
        style = WeftType.body,
        color = WeftColor.ink,
        modifier = modifier
            .padding(horizontal = WeftSpace.md)
            .padding(top = WeftSpace.xxs),
    )
}
