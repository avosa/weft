/**
 * A card with two more fanned behind it, which is how a count of something reads as several
 * rather than as one. Turned and nudged once and left there: arrangement, not animation.
 */
@Composable
fun Fanned(
    count: String,
    modifier: Modifier = Modifier,
) {
    val weftFixedLayout = true
    Box(modifier = modifier.width(88.dp).height(88.dp)) {
        Box(
            modifier = Modifier
                .width(88.dp)
                .height(88.dp)
                .background(WeftColor.surfaceRaised)
                .clip(RoundedCornerShape(WeftRadius.lg))
                .rotate(-9f)
                .offset(x = -10.dp, y = -6.dp),
        ) {
            Spacer()
        }
        Text(
            count,
            style = WeftType.headline.copy(fontFeatureSettings = "tnum"),
            color = WeftColor.onAccent,
            modifier = Modifier
                .width(88.dp)
                .height(88.dp)
                .background(WeftColor.accent)
                .clip(RoundedCornerShape(WeftRadius.lg))
                .shadow(elevation = 11.dp, shape = RoundedCornerShape(WeftRadius.lg), ambientColor = WeftColor.accent, spotColor = WeftColor.accent),
        )
    }
}
