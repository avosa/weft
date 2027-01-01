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

/**
 * What a tap on this does, said in words a screen reader announces. Compose takes the label and an
 * action it may invoke itself; Weft writes the label and leaves the action to the control, so the
 * stand-in takes both and keeps neither.
 */
fun SemanticsPropertyReceiver.onClick(
    label: String? = null,
    action: (() -> Boolean)? = null,
): Unit = Unit

/** What this is, as a role a screen reader names: a button, a heading, an image. */
var SemanticsPropertyReceiver.role: Int
    get() = 0
    set(value) {}

/** What this reads as right now, which a reader announces every time it changes. */
var SemanticsPropertyReceiver.stateDescription: String
    get() = ""
    set(value) {}

/** Whether this is the thing a reader should be taken to, and whether it is a heading. */
fun SemanticsPropertyReceiver.heading(): Unit = Unit

/** Whether the element is the chosen one of its kind right now. */
var SemanticsPropertyReceiver.selected: Boolean
    get() = false
    set(value) {}

/** Whether what is inside this is walked as one region, which an index is read inside. */
var SemanticsPropertyReceiver.isTraversalGroup: Boolean
    get() = false
    set(value) {}

/** Where this falls in the order a reader walks its group: higher is met first. */
var SemanticsPropertyReceiver.traversalIndex: Float
    get() = 0f
    set(value) {}
