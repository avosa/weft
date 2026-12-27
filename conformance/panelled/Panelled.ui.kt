package weft.generated

/**
 * A panel rising from the bottom edge: rounded where it meets the room, square where it meets the
 * screen, because a corner there would show the screen through it.
 */
@Composable
fun Panelled() {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .height(200.dp)
            .background(WeftColor.ink)
            .clip(RoundedCornerShape(topStart = WeftRadius.lg, topEnd = WeftRadius.lg)),
    ) {
        Spacer()
    }
}
