package io.systemprompt.mobile

import android.app.Application

/** Starts the native library before anything else, and owns what lives as long as the process. */
class MobileApplication : Application() {
    /** The app-level holder of the shared library: the one App, the sign-in and the managed configuration. */
    val holder: AppHolder by lazy { AppHolder(this) }

    /** The phone composition in the shared library: one per process, shared with the Rune shell. */
    val app get() = holder.app

    override fun onCreate() {
        super.onCreate()
        NativeLibrary.start(this)
        holder.followProcessLifecycle()
    }
}
