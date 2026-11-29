package io.systemprompt.mobile

import android.content.ActivityNotFoundException
import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import androidx.core.net.toUri
import androidx.lifecycle.lifecycleScope
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.feature.api.Routes
import io.systemprompt.mobile.feature.signin.LibraryVersions
import io.systemprompt.mobile.feature.signin.SignInViewModel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.launch
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile.SignInStep
import uniffi.systemprompt_mobile.diagnostics
import uniffi.systemprompt_mobile_app.libraryVersion

/**
 * The single activity: it hosts the Compose tree, hands the browser sign-in's redirect back to the shared
 * library, and passes a route a notification names to the shell.
 */
class MainActivity : ComponentActivity() {
    private val holder: AppHolder get() = (application as MobileApplication).holder

    private var lockedInstance: String? = null

    private val signIn: SignInViewModel by viewModels { SignInViewModel.factory(holder.signIn(lockedInstance)) }

    /** The route the last intent named ([Routes.EXTRA_ROUTE]), until the shell opens it. */
    private val pendingRoute = MutableStateFlow<String?>(null)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val arguments = readLaunchArguments { intent.getStringExtra(it) }
        arguments?.appVersion?.let { holder.reportVersion(it) }
        lockedInstance = arguments?.lockedInstance ?: holder.managedInstance()
        if (holder.claimStart()) start(arguments)
        if (savedInstanceState == null) receive(intent)
        val versions = LibraryVersions(library = libraryVersion(), core = diagnostics().coreVersion)
        setContent {
            AppTheme {
                AppRoot(
                    holder = holder,
                    signIn = signIn,
                    versions = versions,
                    pendingRoute = pendingRoute,
                    openAddress = ::openAddress
                )
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        receive(intent)
    }

    override fun onResume() {
        super.onResume()
        holder.attach(this)
    }

    override fun onPause() {
        holder.attach(null)
        super.onPause()
    }

    private fun receive(intent: Intent) {
        val data = intent.data
        if (data != null && data.scheme == packageName && data.host == REDIRECT_HOST) {
            signIn.browserRedirect(data.toString())
        }
        intent.getStringExtra(Routes.EXTRA_ROUTE)?.let { pendingRoute.value = it }
    }

    /**
     * The first thing the sign-in does in this process (once, however often the activity is created):
     * restore the sealed credential of the last instance, or, when a debug build was started with launch
     * arguments, sign in with them.
     */
    private fun start(arguments: LaunchArguments?) {
        val machine = holder.signIn(lockedInstance)
        if (machine.state().step != SignInStep.EnterAddress) return
        val last = holder.lastInstance
        when {
            arguments?.instance != null -> lifecycleScope.launch {
                try {
                    signInWith(machine, arguments)
                } catch (error: MobileException) {
                    // Why: a refused plain-HTTP address is thrown, not reported in the sign-in state.
                    signIn.report(error)
                }
            }

            last != null -> signIn.restore(last)
        }
    }

    private fun openAddress(address: String) {
        try {
            startActivity(Intent(Intent.ACTION_VIEW, address.toUri()))
        } catch (_: ActivityNotFoundException) {
            // Why: no app on the device opens the address; the screen still shows it.
        }
    }

    private companion object {
        const val REDIRECT_HOST = "sign-in"
    }
}
