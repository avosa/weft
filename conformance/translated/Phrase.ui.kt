/** A phrase from the app's own catalogue, with and without a hole to fill. */
@Composable
fun Phrase(name: String) {
    Column(verticalArrangement = Arrangement.spacedBy(WeftSpace.sm)) {
        Text(t("feed.quote"), style = WeftType.headline, color = WeftColor.ink)
        Text(t("feed.greeting", mapOf("name" to name)), style = WeftType.body, color = WeftColor.inkMuted)
    }
}
