package io.systemprompt.mobile

import android.app.Activity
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
import kotlinx.coroutines.launch
import uniffi.systemprompt_mobile.App
import uniffi.systemprompt_mobile.AppFacts
import uniffi.systemprompt_mobile.BrowserLauncher
import uniffi.systemprompt_mobile.CleartextPolicy
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile.MobilePlatform
import uniffi.systemprompt_mobile.SignIn
import uniffi.systemprompt_mobile.SignInListener
import uniffi.systemprompt_mobile.SignInOptions
import uniffi.systemprompt_mobile.SignInSnapshot
import uniffi.systemprompt_mobile.SignInStep
import uniffi.systemprompt_mobile_app.openApp
import uniffi.systemprompt_mobile_app.openSignIn

/** What an EMM's managed configuration (res/xml/app_restrictions.xml) sets. */
data class ManagedConfiguration(val instance: String?, val otherInstancesAllowed: Boolean) {
    /** The instance the app is locked to: the managed one, when no other may be added. */
    val lockedInstance: String? get() = instance.takeIf { !otherInstancesAllowed }
}

/**
 * The one place the shared library is held on the Kotlin side: the process's one [App] and [SignIn], opened
 * through the binding library so the Rune shell reads the same two, the process lifecycle driving the app's
 * foreground and background, the browser sheet the sign-in opens, and the last instance a relaunch restores.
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

    /** Work that outlives an activity: the sign-in's first step, the browser's redirect. */
    val processScope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)

    private var started = false

    /** True the first time it is asked in this process: the sign-in is started (restored) once. */
    fun claimStart(): Boolean = !started.also { started = true }

    private var watching = false

    // Why: the watch lives as long as the process; dropping it would end it.
    private var watch: FeatureWatch? = null

    /** The one sign-in of the process, locked to [lockedInstance] when a managed configuration names one. */
    fun signIn(lockedInstance: String?): SignIn {
        val signIn = openSignIn(
            SignInOptions(redirect = redirect, deviceName = Build.MODEL, lockedInstance = lockedInstance),
            browser
        )
        if (!watching) {
            watching = true
            processScope.launch {
                watch = try {
                    signIn.watch(remember)
                } catch (error: MobileException) {
                    Log.w(TAG, "the sign-in could not be watched: $error")
                    null
                }
            }
        }
        return signIn
    }

    /** The browser sign-in's redirect: the app id as a scheme, caught by MainActivity's intent filter. */
    // Why: the host is what the manifest's intent filter names; MainActivity checks the same one.
    val redirect: String get() = context.packageName + "://" + REDIRECT_HOST

    private val preferences = context.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE)

    /** The address of the instance the last session was signed in to: what a relaunch restores. Not a secret. */
    var lastInstance: String?
        get() = preferences.getString(LAST_INSTANCE, null)
        set(value) {
            val editor = preferences.edit()
            if (value == null) editor.remove(LAST_INSTANCE) else editor.putString(LAST_INSTANCE, value)
            editor.apply()
        }

    private val main = Handler(Looper.getMainLooper())

    // Why: a session the person or the instance ended is not restored on the next launch.
    private val remember = object : SignInListener {
        override fun changed(state: SignInSnapshot) {
            main.post {
                when {
                    state.step == SignInStep.SignedIn -> state.instance?.address?.let { lastInstance = it }
                    state.signedOut != null -> lastInstance = null
                }
            }
        }
    }

    /** What a managed configuration (an EMM's app restrictions) sets, if anything. */
    fun managedConfiguration(): ManagedConfiguration {
        val restrictions = context.getSystemService(RestrictionsManager::class.java)?.applicationRestrictions
        return ManagedConfiguration(
            instance = restrictions?.getString(MANAGED_INSTANCE)?.takeIf { it.isNotBlank() },
            otherInstancesAllowed = restrictions?.getBoolean(OTHER_INSTANCES_ALLOWED, true) ?: true
        )
    }

    private var activity = WeakReference<Activity>(null)

    /** The activity the browser sheet opens over; MainActivity attaches itself while it is resumed. */
    fun attach(activity: Activity?) {
        this.activity = WeakReference(activity)
    }

    // Why: the shared library calls this on a runtime worker thread; the sheet opens on the main thread.
    private val browser = object : BrowserLauncher {
        override fun open(url: String) {
            main.post {
                val host = activity.get() ?: return@post
                CustomTabsIntent.Builder().setShowTitle(true).build().launchUrl(host, Uri.parse(url))
            }
        }
    }

    private companion object {
        const val TAG = "MobileHost"
        const val PREFERENCES = "shell"
        const val REDIRECT_HOST = "sign-in"
        const val LAST_INSTANCE = "last_instance"
        const val MANAGED_INSTANCE = "instance_address"
        const val OTHER_INSTANCES_ALLOWED = "other_instances_allowed"

        fun cleartextHosts(): List<String> = BuildConfig.CLEARTEXT_HOSTS.split(',').filter { it.isNotBlank() }
    }
}
