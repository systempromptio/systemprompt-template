package io.systemprompt.mobile

import android.util.Log
import androidx.test.platform.app.InstrumentationRegistry
import kotlinx.coroutines.delay
import kotlinx.coroutines.withTimeout
import uniffi.systemprompt_mobile.App
import uniffi.systemprompt_mobile.BrowserLauncher
import uniffi.systemprompt_mobile.SignIn
import uniffi.systemprompt_mobile.SignInOptions
import uniffi.systemprompt_mobile.SignInPath

/**
 * What the instrumented tests share: where the scripted instance is
 * (scripts/mobile/scripted-instance.sh, the runner argument `instance`), the
 * app's one [App], and the sign-in by pairing code. Everything here calls the
 * generated Kotlin; nothing opens a connection of its own.
 */
object TestInstance {
    const val TAG = "MobileInstrumented"
    const val DISPLAY_NAME = "Scripted Instance"
    const val USER_NAME = "Scripted User"
    const val CONTEXT_ID = "7f1c2a4e-5b6d-4e8f-9a0b-1c2d3e4f5a6b"
    const val SCRIPTED_EVENTS = 5
    private const val DEFAULT_ADDRESS = "http://10.0.2.2:8765"
    private const val DEFAULT_SELF_SIGNED = "https://10.0.2.2:8766"
    private const val REDIRECT = "io.systemprompt.mobile:/sign-in"
    private const val POLL_MILLIS = 100L

    val address: String
        get() = InstrumentationRegistry.getArguments().getString("instance") ?: DEFAULT_ADDRESS

    /** An HTTPS origin on the host with a self-signed certificate (the connected step's `openssl s_server`). */
    val selfSigned: String
        get() = InstrumentationRegistry.getArguments().getString("selfSignedInstance") ?: DEFAULT_SELF_SIGNED

    val application: MobileApplication
        get() = InstrumentationRegistry.getInstrumentation().targetContext.applicationContext as MobileApplication

    val app: App
        get() = application.app

    fun log(message: String) {
        Log.i(TAG, message)
    }

    fun signIn(app: App): SignIn =
        app.signIn(SignInOptions(redirect = REDIRECT, deviceName = "emulator", managed = null, person = null), NoBrowser)

    /** Enters the instance's address, chooses the pairing-code path and redeems [code]. */
    suspend fun pairWith(app: App, code: String): SignIn {
        val signIn = signIn(app)
        signIn.enterAddress(address)
        signIn.choosePath(SignInPath.PAIRING_CODE)
        signIn.pairingCode(code)
        return signIn
    }

    /** Polls [read] until [done] holds, or fails after [timeoutMillis]. */
    suspend fun <T> await(timeoutMillis: Long, read: () -> T, done: (T) -> Boolean): T = withTimeout(timeoutMillis) {
        var value = read()
        while (!done(value)) {
            delay(POLL_MILLIS)
            value = read()
        }
        value
    }

    /** The browser sheet is never opened: these tests sign in by pairing code. */
    private object NoBrowser : BrowserLauncher {
        override fun open(url: String) = error("the pairing-code path opened a browser sheet at $url")
    }
}
