// The models the baseline's capabilities answer with, in the package the project names. What a
// camera gives back is the application's own type, not a shape Weft invented, so the host is where
// they live — and the generated interface imports them from here, as a real application's would.
@file:Suppress("unused")

package com.baseline.models

data class Photo(val id: String)

data class Receipt(val pence: Int)
