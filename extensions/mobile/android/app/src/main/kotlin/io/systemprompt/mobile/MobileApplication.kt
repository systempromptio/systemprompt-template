package io.systemprompt.mobile

import android.app.Application
import android.os.Build
import io.systemprompt.mobile.feature.signin.BoundInstanceDirectory
import io.systemprompt.mobile.feature.signin.InstanceDirectory
import uniffi.systemprompt_mobile.App
import uniffi.systemprompt_mobile.AppFacts
import uniffi.systemprompt_mobile.CleartextPolicy
import uniffi.systemprompt_mobile.MobilePlatform

/** Starts the shared Rust library before anything else, and owns what lives as long as the process. */
class MobileApplication : Application() {
    /** The phone composition in the shared library: one per process, built after [NativeLibrary.start]. */
    val app: App by lazy {
        App(
            AppFacts(
                appId = packageName,
                appVersion = BuildConfig.VERSION_NAME,
                platform = MobilePlatform.ANDROID,
                osVersion = Build.VERSION.RELEASE,
                cleartext = CleartextPolicy(BuildConfig.CLEARTEXT_HOSTS.split(',').filter { it.isNotBlank() })
            )
        )
    }

    /** The instances this app knows, held by the shared library. */
    val instances: InstanceDirectory by lazy { BoundInstanceDirectory(app.instances()) }

    override fun onCreate() {
        super.onCreate()
        NativeLibrary.start(this)
    }
}
