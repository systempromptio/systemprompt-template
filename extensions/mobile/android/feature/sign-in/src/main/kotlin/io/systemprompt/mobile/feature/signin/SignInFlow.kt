package io.systemprompt.mobile.feature.signin

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import uniffi.systemprompt_mobile.SignInPath

/** Every sign_in.* screen before the session, by the screen the state is drawn as. */
@Composable
fun SignInFlow(screen: SignInScreen, versions: LibraryVersions, actions: SignInActions, modifier: Modifier = Modifier) {
    val pairing = rememberPairingEntry()
    // Why: the pairing step is left for the exchange and returned to when a code is refused; only leaving the
    // pairing path altogether starts its entry over.
    val onPairingPath = screen is SignInScreen.Pairing || screen == SignInScreen.Exchanging
    LaunchedEffect(onPairingPath) { if (!onPairingPath) pairing.clear() }
    when (screen) {
        is SignInScreen.Instance -> InstanceScreen(screen, versions, actions.enterAddress, modifier)

        is SignInScreen.BelowMinimum -> BelowMinimumScreen(screen, actions.openUpdate, actions.back, modifier)

        is SignInScreen.Options -> OptionsScreen(screen, actions.choosePath, actions.back, modifier)

        is SignInScreen.Pairing -> PairingScreen(screen, pairing, actions.pairingCode, actions.back, modifier)

        is SignInScreen.Browser -> ProgressScreen(
            tag = SignInTags.BROWSER_WAITING,
            title = stringResource(R.string.sign_in_browser_title),
            body = stringResource(R.string.sign_in_browser_body),
            onCancel = actions.back,
            modifier = modifier
        )

        SignInScreen.Exchanging, SignInScreen.SignedIn -> ProgressScreen(
            tag = SignInTags.EXCHANGING,
            title = stringResource(R.string.sign_in_exchanging_title),
            body = stringResource(R.string.sign_in_exchanging_body),
            modifier = modifier
        )

        SignInScreen.Restoring -> ProgressScreen(
            tag = SignInTags.RESTORING,
            title = stringResource(R.string.sign_in_brand),
            body = stringResource(R.string.sign_in_restoring),
            modifier = modifier
        )
    }
}
