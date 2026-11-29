package io.systemprompt.mobile

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import io.systemprompt.mobile.feature.signin.LibraryVersions
import io.systemprompt.mobile.feature.signin.ProgressScreen
import io.systemprompt.mobile.feature.signin.SessionActions
import io.systemprompt.mobile.feature.signin.SessionFlow
import io.systemprompt.mobile.feature.signin.SessionScreen
import io.systemprompt.mobile.feature.signin.SessionViewModel
import io.systemprompt.mobile.feature.signin.SignInActions
import io.systemprompt.mobile.feature.signin.SignInFlow
import io.systemprompt.mobile.feature.signin.SignInScreen
import io.systemprompt.mobile.feature.signin.SignInTags
import io.systemprompt.mobile.feature.signin.SignInViewModel
import io.systemprompt.mobile.feature.signin.sessionScreen
import io.systemprompt.mobile.feature.signin.signInScreen
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import uniffi.systemprompt_mobile.Session

/**
 * The whole app by state: the sign-in screens until the library reports a signed-in session, then the
 * session's key-trust and sync screens, then the shell once the session has synced.
 */
@Composable
internal fun AppRoot(
    holder: AppHolder,
    signIn: SignInViewModel,
    versions: LibraryVersions,
    pendingRoute: MutableStateFlow<String?>,
    openAddress: (String) -> Unit
) {
    val state by signIn.state.collectAsStateWithLifecycle()
    val screen = signInScreen(state)
    val signedIn = screen == SignInScreen.SignedIn
    LaunchedEffect(signedIn, state.snapshot.signedOut) {
        if (signedIn) {
            state.snapshot.instance?.address?.let { holder.lastInstance = it }
        } else {
            // Why: the session ended (or never began); every ViewModel of it is torn down, and a session the
            // person or the instance ended is not restored on the next launch.
            holder.endSession()
            if (state.snapshot.signedOut != null) holder.lastInstance = null
        }
    }
    if (!signedIn) {
        SignInFlow(
            screen = screen,
            versions = versions,
            actions = SignInActions(
                enterAddress = signIn::enterAddress,
                choosePath = signIn::choosePath,
                pairingCode = signIn::pairingCode,
                back = signIn::back,
                openUpdate = openAddress
            )
        )
        return
    }
    // Why: the sign-in reports SignedIn a moment before the library hands out the session, and no further
    // sign-in snapshot follows; the session is asked for until it is there (a core surface defect, reported).
    val session by produceState<Session?>(initialValue = holder.session()) {
        while (value == null) {
            delay(HANDOFF_POLL_MILLIS)
            value = holder.session()
        }
    }
    val current = session
    if (current == null) {
        Syncing()
    } else {
        SessionHost(holder, current, pendingRoute)
    }
}

@Composable
private fun SessionHost(holder: AppHolder, session: Session, pendingRoute: MutableStateFlow<String?>) {
    val model: SessionViewModel = viewModel(
        viewModelStoreOwner = holder.sessionScope,
        key = SESSION_KEY,
        factory = SessionViewModel.factory(session, holder.processScope)
    )
    val state by model.state.collectAsStateWithLifecycle()
    val actions = SessionActions(
        acceptKey = model::acceptKey,
        acceptChangedKey = model::acceptChangedKey,
        sync = model::sync,
        signOut = model::signOut
    )
    when (val screen = sessionScreen(state.snapshot)) {
        SessionScreen.Ready -> {
            // Why: the snapshot that reports the sync can arrive before the one carrying the admission, and
            // none may follow; the admission is asked for until it is there (a core surface defect, reported).
            val polled by produceState(initialValue = holder.admission()) {
                while (value == null) {
                    delay(HANDOFF_POLL_MILLIS)
                    value = holder.admission()
                }
            }
            val admission = state.snapshot.features ?: polled
            if (admission == null) {
                Syncing()
            } else {
                Shell(
                    holder = holder,
                    signedIn = SignedIn(session, state.snapshot, admission, model::signOut),
                    pendingRoute = pendingRoute
                )
            }
        }

        else -> SessionFlow(screen = screen, actions = actions, fault = state.actionFault)
    }
}

@Composable
private fun Syncing() {
    ProgressScreen(
        tag = SignInTags.SYNCING,
        title = stringResource(R.string.app_name),
        body = stringResource(R.string.shell_syncing)
    )
}

private const val SESSION_KEY = "session"
private const val HANDOFF_POLL_MILLIS = 100L
