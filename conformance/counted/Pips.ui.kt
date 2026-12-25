package weft.generated

@Composable
fun Pips(places: Int, label: String) {
    Row(
        modifier = Modifier.semantics { contentDescription = label },
        horizontalArrangement = Arrangement.spacedBy(WeftSpace.xxs),
    ) {
        (0 until places).forEach { at ->
            Box(modifier = Modifier.width(28.dp).height(5.dp).background(WeftColor.accent)) {
                Spacer(modifier = Modifier)
            }
        }
    }
}
