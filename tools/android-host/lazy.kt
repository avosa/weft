@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.foundation.lazy

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

class LazyListScope {
    fun <T> items(items: List<T>, key: ((T) -> Any)? = null, itemContent: @Composable (T) -> Unit) {
    }

    fun <T> itemsIndexed(items: List<T>, itemContent: @Composable (Int, T) -> Unit) {
    }
}

fun <T> LazyListScope.items(items: List<T>, key: ((T) -> Any)? = null, itemContent: @Composable (T) -> Unit) {
}

fun <T> LazyListScope.itemsIndexed(items: List<T>, itemContent: @Composable (Int, T) -> Unit) {
}

@Composable
fun LazyColumn(
    modifier: Modifier = Modifier,
    verticalArrangement: Arrangement.Spaced? = null,
    content: LazyListScope.() -> Unit,
) {
    LazyListScope().content()
}
