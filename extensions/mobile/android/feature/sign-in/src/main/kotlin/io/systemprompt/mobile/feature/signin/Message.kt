package io.systemprompt.mobile.feature.signin

import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource

/** A string of the catalogue and the values it is formatted with. */
data class Message(@param:StringRes val id: Int, val args: List<String> = emptyList())

@Composable
fun Message.text(): String = when (args.size) {
    0 -> stringResource(id)
    1 -> stringResource(id, args[0])
    else -> stringResource(id, args[0], args[1])
}
