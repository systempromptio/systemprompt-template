package io.systemprompt.mobile.feature.signin

/** What the session screens can ask of the session. */
data class SessionActions(
    val acceptKey: () -> Unit,
    val acceptChangedKey: () -> Unit,
    val sync: () -> Unit,
    val signOut: () -> Unit
)
