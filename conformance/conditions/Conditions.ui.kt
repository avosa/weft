/** Two independent conditions, and one condition made of several operators. */
@Composable
fun Conditions(
    count: Double,
    note: String?,
    live: Boolean,
) {
    Column(verticalArrangement = Arrangement.spacedBy(WeftSpace.sm)) {
        if (count == 1 && live || count > 3) {
            Text("busy", style = WeftType.headline, color = WeftColor.ink)
        }
        if (note != null) {
            Text(note, style = WeftType.body, color = WeftColor.inkMuted)
        }
    }
}
