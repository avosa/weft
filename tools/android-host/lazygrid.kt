@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.foundation.lazy.grid

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

/** How a grid's columns are counted, of which Weft writes only the fixed kind. */
sealed class GridCells {
    class Fixed(val count: Int) : GridCells()
}

class LazyGridScope {
    fun item(content: @Composable () -> Unit) {
    }

    fun <T> items(items: List<T>, key: ((T) -> Any)? = null, itemContent: @Composable (T) -> Unit) {
    }

    fun <T> itemsIndexed(items: List<T>, itemContent: @Composable (Int, T) -> Unit) {
    }
}

fun <T> LazyGridScope.items(items: List<T>, key: ((T) -> Any)? = null, itemContent: @Composable (T) -> Unit) {
}

fun <T> LazyGridScope.itemsIndexed(items: List<T>, itemContent: @Composable (Int, T) -> Unit) {
}

@Composable
fun LazyVerticalGrid(
    columns: GridCells,
    modifier: Modifier = Modifier,
    horizontalArrangement: Arrangement.Spaced? = null,
    verticalArrangement: Arrangement.Spaced? = null,
    content: LazyGridScope.() -> Unit,
) {
    LazyGridScope().content()
}
