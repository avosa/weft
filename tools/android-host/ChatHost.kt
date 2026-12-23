// The app's own types, which Weft never writes: the model, the two brand components the adapter
// file names, and the image loader the Android support file leaves to the app.
@file:Suppress("unused", "UNUSED_PARAMETER")

package weft.generated

import androidx.compose.foundation.Painter
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color

data class Conversation(
    val id: String,
    val name: String,
    val time: String,
    val preview: String,
    val avatarUrl: String,
) {
    companion object {
        val weftPreview = Conversation("1", "Ada", "09:14", "See you then", "")
    }
}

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
