/** A shell that draws the greeting beside it. */
@Composable
fun Shell(
    title: String,
    onPicked: () -> Unit = {},
) {
    Column(verticalArrangement = Arrangement.spacedBy(WeftSpace.md)) {
        Greeting(name = title, onGreet = { onPicked() })
        Text("below", style = WeftType.body, color = WeftColor.inkMuted)
    }
}
