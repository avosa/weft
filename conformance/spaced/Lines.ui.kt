package weft.generated

@Composable
fun Lines(said: String) {
    Column {
        Text(
            said,
            style = WeftType.body,
            lineHeight = 4.sp,
            letterSpacing = 0.4.sp,
            color = WeftColor.ink,
        )
    }
}
