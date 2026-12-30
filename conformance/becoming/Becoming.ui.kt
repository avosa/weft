/**
 * A gauge that pops the moment a count runs past what there is room for, and then holds still.
 *
 * Not when it arrives, and not while it stays past: the one moment it crosses. A component that
 * could only say "when I arrive" had to say nothing at all here, because arriving is not what
 * happened — a reader typed one letter too many, and the thing that says so has to say it then.
 *
 * Somebody who asked for less movement is given it already in place.
 */
@Composable
fun Becoming(said: String, over: Boolean = false) {
    val popped = weftOnce(WeftDuration.quick, on = over)
    Text(
        said,
        style = WeftType.body,
        color = if (over) WeftColor.accent else WeftColor.inkMuted,
        modifier = Modifier.scale(1 + popped * 0.14),
    )
}
