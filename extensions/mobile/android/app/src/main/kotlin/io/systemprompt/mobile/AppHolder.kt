package io.systemprompt.mobile

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Context
import android.content.RestrictionsManager
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.util.Log
import androidx.browser.customtabs.CustomTabsIntent
import androidx.lifecycle.DefaultLifecycleObserver
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.ProcessLifecycleOwner
import java.lang.ref.WeakReference
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import uniffi.systemprompt_mobile.App
import uniffi.systemprompt_mobile.AppBuild
import uniffi.systemprompt_mobile.AppFacts
import uniffi.systemprompt_mobile.CleartextPolicy
import uniffi.systemprompt_mobile.ManagedConfig
import uniffi.systemprompt_mobile.MobilePlatform
import uniffi.systemprompt_mobile.PersonSignIn
import uniffi.systemprompt_mobile.SignInOptions
import uniffi.systemprompt_mobile_app.openApp
import uniffi.systemprompt_mobile_app.setSignInOptions

/**
 * The one place the shared library is held on the Kotlin side: the process's one [App], opened through the
 * binding library so the Rune shell reads the same one, the sign-in options the shell's one sign-in is built
 * from, the process lifecycle driving the app's foreground and background, and the Custom Tab the shell's
 * addresses open in.
 */
class AppHolder(private val context: Context) {
    private var appVersion: String = BuildConfig.VERSION_NAME
    private var built = false

    /** The phone composition: built on first use, after [NativeLibrary.start]. */
    val app: App by lazy {
        built = true
        openApp(
            AppFacts(
                appId = context.packageName,
                appVersion = appVersion,
                platform = MobilePlatform.ANDROID,
                osVersion = Build.VERSION.RELEASE,
                cleartext = CleartextPolicy(
                    build = if (BuildConfig.DEBUG) AppBuild.DEBUG else AppBuild.RELEASE,
                    debugHosts = cleartextHosts()
                ),
                productFeatures = emptyList(),
                host = "harness"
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

    /** Work that outlives an activity: the first manifest key a debug launch trusts, a push token's fetch. */
    val processScope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)

    private var started = false

    /** True the first time it is asked in this process: the launch arguments are applied once. */
    fun claimStart(): Boolean = !started.also { started = true }

    /**
     * Records the options the shell's one sign-in is built from, under [managed] when a console manages the
     * app (core enforces it, and a configuration it refuses is the shell's sign-in fault).
     */
    fun recordSignInOptions(managed: ManagedConfig?) {
        // Why: the shell waits for both the app and the options; touching it opens the one App.
        app.run {
            setSignInOptions(
                SignInOptions(redirect = redirect, deviceName = Build.MODEL, managed = managed, person = person)
            )
        }
    }

    /** The browser sign-in's redirect: the app id as a scheme, caught by MainActivity's intent filter. */
    // Why: the host is what the manifest's intent filter names; MainActivity checks the same one.
    val redirect: String get() = context.packageName + "://" + REDIRECT_HOST

    /**
     * The operator's person_ui client for the phone (services/identity/phone-person-ui.yaml); an instance that
     * declares none leaves the person's UI session absent and the sign-in stands.
     */
    private val person: PersonSignIn
        get() = PersonSignIn(
            clientId = PERSON_CLIENT,
            redirectUri = context.packageName + ":/person-ui",
            scope = "user"
        )

    /**
     * The managed configuration an EMM's app restrictions (res/xml/app_restrictions.xml) set, passed to core as
     * it is; null when no console manages the app.
     */
    fun managedConfiguration(): ManagedConfig? {
        val restrictions = context.getSystemService(RestrictionsManager::class.java)?.applicationRestrictions
        if (restrictions == null || restrictions.isEmpty) return null
        return ManagedConfig(
            defaultInstance = restrictions.getString(MANAGED_INSTANCE)?.takeIf { it.isNotBlank() },
            pinnedManifestKey = restrictions.getString(MANIFEST_KEY)?.takeIf { it.isNotBlank() },
            otherInstancesAllowed = restrictions.getBoolean(OTHER_INSTANCES_ALLOWED, true)
        )
    }

    private val main = Handler(Looper.getMainLooper())

    private var activity = WeakReference<Activity>(null)

    /** The activity the Custom Tab opens over; MainActivity attaches itself while it is resumed. */
    fun attach(activity: Activity?) {
        this.activity = WeakReference(activity)
    }

    /**
     * Opens [url] (the browser sign-in's page, a download address) in a Custom Tab over the attached activity.
     * Callable from any thread; the tab opens on the main thread.
     */
    // Why: the address can carry a sign-in state or a signed download, so neither log line names it; a device
    // with no browser, or no activity in front, is logged rather than a crash.
    fun openInBrowser(url: String) {
        main.post {
            val host = activity.get()
            if (host == null) {
                Log.w(TAG, "no activity is in front to open an address over")
                return@post
            }
            try {
                CustomTabsIntent.Builder().setShowTitle(true).build().launchUrl(host, Uri.parse(url))
            } catch (_: ActivityNotFoundException) {
                Log.w(TAG, "no app on the device opens the address")
            }
        }
    }

    private companion object {
        const val TAG = "MobileHost"
        const val REDIRECT_HOST = "sign-in"
        const val PERSON_CLIENT = "phone-person-ui"
        const val MANAGED_INSTANCE = "instance_address"
        const val MANIFEST_KEY = "manifest_key"
        const val OTHER_INSTANCES_ALLOWED = "other_instances_allowed"

        fun cleartextHosts(): List<String> = BuildConfig.CLEARTEXT_HOSTS.split(',').filter { it.isNotBlank() }
    }
}
