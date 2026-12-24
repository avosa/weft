@Composable
fun Gallery(
    title: String,
    note: String,
    url: String,
    shown: Boolean,
    onPick: () -> Unit = {},
) {
    Column(
        modifier = Modifier
            .verticalScroll(rememberScrollState())
            .padding(WeftSpace.lg)
            .background(WeftColor.surface)
            .fillMaxWidth(),
        verticalArrangement = Arrangement.spacedBy(WeftSpace.md),
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(WeftSpace.sm),
            verticalAlignment = Alignment.Center,
        ) {
            WeftImage(
                url = url,
                fit = WeftFit.Cover,
                modifier = Modifier
                    .aspectRatio(1.78f)
                    .clip(RoundedCornerShape(WeftRadius.md))
                    .clearAndSetSemantics {},
            )
            Column(
                modifier = Modifier.widthIn(max = 320.dp),
                verticalArrangement = Arrangement.spacedBy(WeftSpace.xs),
            ) {
                Text(title, style = WeftType.headline, color = WeftColor.ink, maxLines = 1)
                Text(
                    note,
                    style = WeftType.body,
                    color = WeftColor.inkMuted,
                    modifier = Modifier.alpha(0.8),
                )
            }
            WeftImage(
                name = "star",
                fit = WeftFit.Fit,
                modifier = Modifier.clearAndSetSemantics {},
            )
            Spacer()
            Button(
                onClick = { onPick() },
                modifier = Modifier.semantics {
                    contentDescription = "Pick"
                    onClick(label = "Shows the detail", action = null)
                },
            ) {
                Text("Pick", style = WeftType.body, color = WeftColor.accent)
            }
        }
        HorizontalDivider()
        Box(contentAlignment = Alignment.Center, modifier = Modifier.width(120.dp)) {
            if (shown) {
                Text("shown", style = WeftType.body, color = WeftColor.ink)
            } else {
                Text("hidden", style = WeftType.body, color = WeftColor.inkMuted)
            }
        }
    }
}
