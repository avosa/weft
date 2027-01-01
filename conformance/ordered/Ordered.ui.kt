package weft.generated

/**
 * A card whose alert is read before the heading above it, wherever it is written: the order a
 * reader walks a screen is the design's, not the order the markup happens to take.
 */
@Composable
fun Ordered(title: String, alert: String) {
    Column(verticalArrangement = Arrangement.spacedBy(WeftSpace.sm), horizontalAlignment = Alignment.Start) {
        Text(title, style = WeftType.headline, color = WeftColor.ink, modifier = Modifier.semantics { heading() })
        Text(alert, style = WeftType.body, color = WeftColor.ink, modifier = Modifier.semantics { isTraversalGroup = true; traversalIndex = 2f })
    }
}
