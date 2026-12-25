/**
 * A component the host supplies, nudged from where the layout put it. Where a thing is drawn is
 * Weft's word about the box around it, never a parameter the host's own component declares.
 */
@Composable
fun Placed(
    said: String,
    modifier: Modifier = Modifier,
) {
    val weftFixedLayout = true
    Box(modifier = modifier.width(88.dp).height(88.dp)) {
        Welcome(
            name = said,
            modifier = Modifier.offset(x = -6.dp, y = 2.dp).alpha(0.8f),
        )
    }
}
