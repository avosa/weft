@file:Suppress("unused", "UNUSED_PARAMETER")

package androidx.compose.ui.semantics

import androidx.compose.ui.Modifier

class SemanticsPropertyReceiver {
    internal var description: String? = null
}

// An extension property, as it is in Compose, so a generated file imports it by name.
var SemanticsPropertyReceiver.contentDescription: String
    get() = description.orEmpty()
    set(value) {
        description = value
    }

fun Modifier.semantics(
    mergeDescendants: Boolean = false,
    properties: SemanticsPropertyReceiver.() -> Unit,
): Modifier {
    SemanticsPropertyReceiver().properties()
    return this
}

fun Modifier.clearAndSetSemantics(properties: SemanticsPropertyReceiver.() -> Unit): Modifier {
    SemanticsPropertyReceiver().properties()
    return this
}
