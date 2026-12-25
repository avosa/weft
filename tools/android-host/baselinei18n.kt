// The same catalogue under the regression baseline's own package name, which that project names
// in its weft.config. Two projects, two packages, one stand-in each.
@file:Suppress("unused", "UNUSED_PARAMETER")

package com.baseline.i18n

/** Every client already carries this; Weft only writes the call. */
fun t(key: String): String = key

fun t(key: String, holes: Map<String, Any?>): String = key
