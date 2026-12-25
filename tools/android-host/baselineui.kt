@file:Suppress("unused", "UNUSED_PARAMETER")

package com.baseline.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

/**
 * The one adapter the regression baseline declares: a component the host application supplies and
 * Weft only calls. Calling a host's own component has to read the same in all three languages,
 * which is what the corpus leans on it for, so the stand-in is its signature and nothing else.
 */
@Composable
fun Welcome(name: String, onGreet: () -> Unit = {}, modifier: Modifier = Modifier) = Unit
