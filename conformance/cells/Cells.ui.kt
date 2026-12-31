package weft.generated

/** Four cells in a grid, one of them only when asked for: a grid holds what is written into it,
 *  not only what a loop puts there. */
@Composable
fun Cells(
    more: Boolean = false,
) {
    LazyVerticalGrid(
        columns = GridCells.Fixed(2),
        horizontalArrangement = Arrangement.spacedBy(WeftSpace.xs),
        verticalArrangement = Arrangement.spacedBy(WeftSpace.xs),
    ) {
        item {
            Text("One", style = WeftType.body, color = WeftColor.ink)
        }
        item {
            Text("Two", style = WeftType.body, color = WeftColor.ink)
        }
        item {
            if (more) {
                Text("Three", style = WeftType.body, color = WeftColor.ink)
            }
        }
    }
}
