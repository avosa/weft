// The app's own translation catalogue, in the app's own package, which the project names in
// weft.config. The generated code imports it from there, the way a real application's would.
@file:Suppress("unused", "UNUSED_PARAMETER")

package com.chat.i18n

/** Every client already carries this; Weft only writes the call. */
fun t(key: String): String = key

fun t(key: String, holes: Map<String, Any?>): String = key
