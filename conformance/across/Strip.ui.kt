package weft.generated

@Composable
fun Strip(words: List<String>) {
    Column(modifier = Modifier.horizontalScroll(rememberScrollState())) {
        Row(horizontalArrangement = Arrangement.spacedBy(WeftSpace.sm)) {
            words.forEach { word ->
                Text(word, style = WeftType.body, color = WeftColor.ink)
            }
        }
    }
}
