package weft.generated

/**
 * The outline of something that is not there yet: a block drawn in dashes, in the shape of what is
 * coming. A solid edge would read as a thing in its own right.
 */
@Composable
fun Dashed(said: String = "") {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(WeftSpace.md)
            .clip(RoundedCornerShape(WeftRadius.lg))
            .weftDashedBorder(1.dp, WeftColor.border, WeftRadius.lg, 6.dp),
    ) {
        Text(said, style = WeftType.footnote, color = WeftColor.inkMuted)
    }
}
