package io.systemprompt.mobile

import android.content.Context

/**
 * The app's one native library: the Rune host with the shared Rust library
 * linked in. [start] loads it and hands it the application context, which
 * its certificate verifier and Keystore sealer need before the first call;
 * nothing in the generated bindings may be called before it.
 *
 * The library exports [initialisePlatform] under this object's qualified name
 * (core's android_initialiser! in extensions/mobile/core/src/lib.rs), so
 * moving or renaming the object means renaming that symbol there.
 */
object NativeLibrary {
    private const val NAME = "systemprompt_ui_android"

    fun start(context: Context) {
        System.loadLibrary(NAME)
        initialisePlatform(context.applicationContext)
    }

    @JvmStatic
    private external fun initialisePlatform(context: Context)
}
