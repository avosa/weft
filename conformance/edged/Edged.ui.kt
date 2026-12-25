package weft.generated

@Composable
fun Edged(said: String) {
    Column(modifier = Modifier.padding(top = weftSafeTop).padding(bottom = weftSafeBottom)) {
        Text(said, style = WeftType.body, color = WeftColor.ink)
    }
}
