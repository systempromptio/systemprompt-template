package io.systemprompt.mobile

import android.app.Activity
import android.content.Context
import android.content.RestrictionsManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import androidx.browser.customtabs.CustomTabsIntent
import androidx.core.content.edit
import androidx.core.net.toUri
import androidx.lifecycle.DefaultLifecycleObserver
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.ProcessLifecycleOwner
import androidx.lifecycle.ViewModelStore
import androidx.lifecycle.ViewModelStoreOwner
import java.lang.ref.WeakReference
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import uniffi.systemprompt_mobile.App
import uniffi.systemprompt_mobile.AppFacts
import uniffi.systemprompt_mobile.BrowserLauncher
import uniffi.systemprompt_mobile.CleartextPolicy
import uniffi.systemprompt_mobile.FeatureAdmission
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile.MobilePlatform
import uniffi.systemprompt_mobile.Session
import uniffi.systemprompt_mobile.SignIn
import uniffi.systemprompt_mobile.SignInOptions

/**
 * The one place the shared library is held: it builds the process's one [App], drives its foreground and
 * background from the process lifecycle, gives out the sign-in, the session and the feature admission, and owns
 * the store every signed-in ViewModel lives in, which [endSession] clears so signing out tears them all down.
 */
class AppHolder(private val context: Context) {
    private var appVersion: String = BuildConfig.VERSION_NAME
    private var built = false

    /** The phone composition in the shared library: built on first use, after [NativeLibrary.start]. */
    val app: App by lazy {
        built = true
        App(
            AppFacts(
                appId = context.packageName,
                appVersion = appVersion,
                platform = MobilePlatform.ANDROID,
                osVersion = Build.VERSION.RELEASE,
                cleartext = CleartextPolicy(cleartextHosts())
            )
        )
    }

    /**
     * Reports [version] to the shared library instead of the build's own. Only the debug launch arguments call
     * this, before anything touches [app]; afterwards it has no effect.
     */
    fun reportVersion(version: String) {
        if (!built) appVersion = version
    }

    /** App.foreground() when the first activity starts, App.background() when the last one stops. */
    fun followProcessLifecycle() {
        ProcessLifecycleOwner.get().lifecycle.addObserver(
            object : DefaultLifecycleObserver {
                override fun onStart(owner: LifecycleOwner) = app.foreground()

                override fun onStop(owner: LifecycleOwner) = app.background()
            }
        )
    }

    private var signIn: SignIn? = null
    private var started = false

    /** True the first time it is asked in this process: the sign-in is started (restored) once. */
    fun claimStart(): Boolean = !started.also { started = true }

    /** The one sign-in of the process, locked to [lockedInstance] when a managed configuration names one. */
    fun signIn(lockedInstance: String?): SignIn = signIn ?: app.signIn(
        SignInOptions(redirect = redirect, deviceName = Build.MODEL, lockedInstance = lockedInstance),
        browser
    ).also { signIn = it }

    /** The browser sign-in's redirect: the app id as a scheme, caught by MainActivity's intent filter. */
    // Why: the host is what the manifest's intent filter names; MainActivity checks the same one.
    val redirect: String get() = redirectOverride ?: (context.packageName + "://" + REDIRECT_HOST)

    /**
     * A loopback redirect for the instrumented tests: core's scripted instance redirects only to loopback
     * addresses, so the browser test signs in with one and hands the redirect to the activity itself.
     */
    @Volatile
    var redirectOverride: String? = null

    /** The signed-in session, or null when nobody is signed in. */
    fun session(): Session? = try {
        app.session()
    } catch (_: MobileException.NotSignedIn) {
        null
    }

    /** What the applied policy admits, or null before the first sync (NotSynced) or after sign-out. */
    fun admission(): FeatureAdmission? = try {
        app.featureAdmission()
    } catch (_: MobileException.NotSynced) {
        null
    } catch (_: MobileException.NotSignedIn) {
        null
    }

    /** Work that must outlive the session's ViewModels, such as signing out. */
    val processScope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)

    private var store = ViewModelStore()

    /** Where every ViewModel of the signed-in session lives: home's, the session's and every feature's. */
    val sessionScope: ViewModelStoreOwner = object : ViewModelStoreOwner {
        override val viewModelStore: ViewModelStore get() = store
    }

    /** Clears every signed-in ViewModel (each cancels its watch) and starts an empty store for the next session. */
    fun endSession() {
        store.clear()
        store = ViewModelStore()
    }

    private val preferences = context.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE)

    /** The address of the instance the last session was signed in to: what a relaunch restores. Not a secret. */
    var lastInstance: String?
        get() = preferences.getString(LAST_INSTANCE, null)
        set(value) = preferences.edit {
            if (value == null) remove(LAST_INSTANCE) else putString(LAST_INSTANCE, value)
        }

    /** The instance a managed configuration (an EMM's app restrictions) fixes the app to, if any. */
    fun managedInstance(): String? {
        val restrictions = context.getSystemService(RestrictionsManager::class.java)?.applicationRestrictions
        return restrictions?.getString(MANAGED_INSTANCE)?.takeIf { it.isNotBlank() }
    }

    private var activity = WeakReference<Activity>(null)

    /** The activity the browser sheet opens over; MainActivity attaches itself while it is resumed. */
    fun attach(activity: Activity?) {
        this.activity = WeakReference(activity)
    }

    private val main = Handler(Looper.getMainLooper())

    // Why: the shared library calls this on a runtime worker thread; the sheet opens on the main thread.

    /**
     * Replaces the Custom Tab for the instrumented tests, which follow the instance's authorise page in a
     * WebView and deliver its redirect to the app's intent filter the way a browser would.
     */
    @Volatile
    var browserOverride: ((String) -> Unit)? = null

    private val browser = object : BrowserLauncher {
        override fun open(url: String) {
            browserOverride?.let { return it(url) }
            main.post {
                val host = activity.get() ?: return@post
                CustomTabsIntent.Builder().setShowTitle(true).build().launchUrl(host, url.toUri())
            }
        }
    }

    private companion object {
        const val PREFERENCES = "shell"
        const val REDIRECT_HOST = "sign-in"
        const val LAST_INSTANCE = "last_instance"
        const val MANAGED_INSTANCE = "instance_address"

        fun cleartextHosts(): List<String> = BuildConfig.CLEARTEXT_HOSTS.split(',').filter { it.isNotBlank() }
    }
}
