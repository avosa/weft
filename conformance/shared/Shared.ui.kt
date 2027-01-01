package weft.generated

/**
 * Two or three places a caller fills: side by side, or one beside two stacked. A place filled
 * under a row here and a column there carries no scope, and each takes the room it asks for.
 */
@Composable
fun Shared(
    count: Int = 2,
    first: @Composable RowScope.() -> Unit = {},
    second: @Composable () -> Unit = {},
    third: @Composable ColumnScope.() -> Unit = {},
) {
    Row(
        modifier = Modifier.fillMaxHeight().fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(WeftSpace.xxxs, Alignment.CenterHorizontally),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(modifier = Modifier.weight(1f).fillMaxHeight().fillMaxWidth()) {
            first()
        }
        if (count == 2) {
            Box(modifier = Modifier.weight(1f).fillMaxHeight().fillMaxWidth()) {
                second()
            }
        }
        if (count == 3) {
            Column(
                modifier = Modifier.weight(1f).fillMaxHeight().fillMaxWidth(),
                verticalArrangement = Arrangement.spacedBy(WeftSpace.xxxs, Alignment.CenterVertically),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                Box(modifier = Modifier.weight(1f).fillMaxHeight().fillMaxWidth()) {
                    second()
                }
                Box(modifier = Modifier.weight(1f).fillMaxHeight().fillMaxWidth()) {
                    third()
                }
            }
        }
    }
}
