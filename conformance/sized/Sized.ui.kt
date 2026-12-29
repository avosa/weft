/**
 * Letters that have to be a share of something the caller sized: the initials on a disc as wide
 * as the face it stands in for. The scale cannot answer this one, because the size is the
 * caller's, so the token is taken at a size the component works out — and everything else about
 * the type, the family and the weight and the spacing, stays the scale's.
 */
@Composable
fun Sized(letters: String, size: Dp = WeftSpace.md) {
    Box(
        modifier = Modifier.width(size).height(size),
        contentAlignment = Alignment.Center,
    ) {
        Text(letters, style = WeftType.body.at(size * 0.4), color = WeftColor.ink)
    }
}
