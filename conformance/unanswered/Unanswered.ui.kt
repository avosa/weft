/**
 * A question with two answers, which starts with neither of them given.
 */
@Composable
fun Unanswered(question: String) {
    var said by remember { mutableStateOf<Boolean?>(null) }
    Column(verticalArrangement = Arrangement.spacedBy(WeftSpace.sm)) {
        Text(question, style = WeftType.body, color = WeftColor.ink)
        Button(
            onClick = { said = true },
            modifier = Modifier.semantics { contentDescription = "Yes" },
        ) {
            Text(
                "Yes",
                style = WeftType.body,
                color = if (said == true) WeftColor.accent else WeftColor.inkMuted,
            )
        }
        Button(
            onClick = { said = false },
            modifier = Modifier.semantics { contentDescription = "No" },
        ) {
            Text(
                "No",
                style = WeftType.body,
                color = if (said == false) WeftColor.accent else WeftColor.inkMuted,
            )
        }
    }
}
