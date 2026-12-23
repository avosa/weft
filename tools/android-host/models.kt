// The app's own model, in the app's own package, which the project names in weft.config. The
// generated code imports it from there, the way a real application's would.
@file:Suppress("unused")

package com.chat.models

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
