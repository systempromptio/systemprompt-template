package io.systemprompt.mobile

import android.Manifest
import android.app.Activity
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import java.lang.ref.WeakReference
import kotlinx.coroutines.launch
import uniffi.systemprompt_mobile_app.DictationReport
import uniffi.systemprompt_mobile_app.DictationStop
import uniffi.systemprompt_mobile_app.PhoneServices
import uniffi.systemprompt_mobile_app.dictationChanged
import uniffi.systemprompt_mobile_app.pushTokenIssued

/**
 * The platform services the shell asks for, on the main thread: the camera's pairing-code scan
 * ([PairingScanActivity]), the platform recogniser ([Dictation], text only), the push token from the
 * provider this build links ([PushTokens]), and Android's permission to post notifications (asked for from
 * Android 13; granted with the install before it) with the way to its settings, and an address opened in a
 * Custom Tab ([AppHolder.openInBrowser]). Each answers through the binding library's delivery functions.
 *
 * The library calls every override from Rune's thread or the client's runtime threads, never the main thread,
 * so each one posts its work to the main thread. The activity is held weakly: a recreated activity installs a
 * new instance, and calls that reach this one after its activity is gone do nothing.
 */
class HostServices(activity: Activity) : PhoneServices {
    private val activity = WeakReference(activity)
    private val holder = (activity.application as MobileApplication).holder
    private val dictation = Dictation(activity.applicationContext)
    private val main = Handler(Looper.getMainLooper())

    /** The notification permission as the feed hears it. */
    val push = PushPermissions(activity)

    // Why: a call posted before the activity was destroyed runs after it; it must not start the recogniser
    // again or open anything over a finished activity.
    private fun live(): Activity? = activity.get()?.takeUnless { it.isDestroyed }

    override fun scanPairingCode() {
        main.post {
            val host = live() ?: return@post
            host.startActivity(Intent(host, PairingScanActivity::class.java))
        }
    }

    override fun startDictation() {
        main.post {
            val host = live() ?: return@post
            if (host.checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED) {
                dictation.start()
            } else {
                host.requestPermissions(arrayOf(Manifest.permission.RECORD_AUDIO), DICTATION_PERMISSION)
            }
        }
    }

    override fun stopDictation() {
        main.post { dictation.stop() }
    }

    override fun requestPushToken() {
        main.post {
            val source = PushTokens.source
            if (source == null) {
                pushTokenIssued(null)
            } else {
                holder.processScope.launch { pushTokenIssued(source.token()?.takeIf { it.isNotBlank() }) }
            }
        }
    }

    override fun requestPushPermission() {
        main.post {
            val host = live() ?: return@post
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                host.requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), PUSH_PERMISSION)
            } else {
                push.report()
            }
        }
    }

    override fun openNotificationSettings() {
        main.post {
            val host = live() ?: return@post
            host.startActivity(
                Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS)
                    .putExtra(Settings.EXTRA_APP_PACKAGE, host.packageName)
            )
        }
    }

    override fun openUrl(url: String) {
        holder.openInBrowser(url)
    }

    /** The answer to the microphone permission the first dictation asked for. */
    fun dictationPermission(granted: Boolean) {
        if (granted) {
            dictation.start()
        } else {
            dictationChanged(DictationReport.Stopped(DictationStop.NO_PERMISSION))
        }
    }

    fun release() {
        dictation.release()
    }

    companion object {
        const val DICTATION_PERMISSION = 0x5350
        const val PUSH_PERMISSION = 0x5351
    }
}
