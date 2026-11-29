package io.systemprompt.mobile.feature.signin

import uniffi.systemprompt_mobile.SignInPath

/** What the sign-in screens can ask of the sign-in, and of the platform (an update's store page). */
data class SignInActions(
    val enterAddress: (String) -> Unit,
    val choosePath: (SignInPath) -> Unit,
    val pairingCode: (String) -> Unit,
    val back: () -> Unit,
    val openUpdate: (String) -> Unit
)
