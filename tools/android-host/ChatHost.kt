// The app's own translation catalogue, which every client already carries and Weft never writes.
// The app's own types, which Weft never writes: the two brand components the adapter file names,
// and the image loader the Android support file leaves to the app. The model lives in the app's
// own package, in models.kt.
@file:Suppress("unused", "UNUSED_PARAMETER")

package weft.generated

import androidx.compose.foundation.Painter
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color

@Composable
fun ChatAvatar(url: String, size: String, modifier: Modifier = Modifier) {
}

@Composable
fun UnreadDot(modifier: Modifier = Modifier) {
}

@Composable
internal fun weftImageLoader(
    url: String,
    contentDescription: String?,
    scale: Any?,
    modifier: Modifier,
) {
}

internal fun weftResource(name: String): Int = 0

