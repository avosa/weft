package weft.generated

/**
 * A bar two sides share by their points: each side's stretch is its share of the row, and the
 * two together are the whole of it whatever the share.
 */
@Composable
fun Banded(
    share: Double = 0.5,
) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(WeftSpace.xs, Alignment.CenterHorizontally),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Row(
            modifier = Modifier.background(WeftColor.ink).weight((share).toFloat()).height(8.dp),
            horizontalArrangement = Arrangement.spacedBy(WeftSpace.xs),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Spacer(Modifier.weight(1f))
        }
        Row(
            modifier = Modifier
                .background(WeftColor.border)
                .weight((1.0 - share).toFloat())
                .height(8.dp),
            horizontalArrangement = Arrangement.spacedBy(WeftSpace.xs),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Spacer(Modifier.weight(1f))
        }
    }
}
