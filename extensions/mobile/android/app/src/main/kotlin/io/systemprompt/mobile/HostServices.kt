package io.systemprompt.mobile

import android.Manifest
import android.app.Activity
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.provider.Settings
import java.lang.ref.WeakReference
import kotlinx.coroutines.launch
import uniffi.systemprompt_mobile_app.DictationReport
import uniffi.systemprompt_mobile_app.DictationStop
import uniffi.systemprompt_mobile_app.PhoneServices
import uniffi.systemprompt_mobile_app.PushPermission
import uniffi.systemprompt_mobile_app.dictationChanged
import uniffi.systemprompt_mobile_app.pushPermissionChanged
import uniffi.systemprompt_mobile_app.pushTokenIssued

/**
 * The platform services the shell asks for, on the main thread: the camera's pairing-code scan
 * ([PairingScanActivity]), the platform recogniser ([Dictation], text only), the push token from the
 * provider this build links ([PushTokens]), and Android's permission to post notifications (asked for from
 * Android 13; granted with the install before it) with the way to its settings. Each answers through the
 * binding library's delivery functions.
 */
class HostServices(activity: Activity) : PhoneServices {
    private val activity = WeakReference(activity)
    private val dictation = Dictation(activity.applicationContext)

    override fun scanPairingCode() {
        val host = activity.get() ?: return
        host.startActivity(Intent(host, PairingScanActivity::class.java))
    }

    override fun startDictation() {
        val host = activity.get() ?: return
        if (host.checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED) {
            dictation.start()
        } else {
            host.requestPermissions(arrayOf(Manifest.permission.RECORD_AUDIO), DICTATION_PERMISSION)
        }
    }

    override fun stopDictation() {
        dictation.stop()
    }

    override fun requestPushToken() {
        val source = PushTokens.source
        if (source == null) {
            pushTokenIssued(null)
            return
        }
        val host = activity.get() ?: return
        (host.application as MobileApplication).holder.processScope.launch {
            pushTokenIssued(source.token()?.takeIf { it.isNotBlank() })
        }
    }

    override fun requestPushPermission() {
        val host = activity.get() ?: return
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            host.requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), PUSH_PERMISSION)
        } else {
            reportPushPermission()
        }
    }

    override fun openNotificationSettings() {
        val host = activity.get() ?: return
        host.startActivity(
            Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS)
                .putExtra(Settings.EXTRA_APP_PACKAGE, host.packageName)
        )
    }

    /** The answer to the notification permission the feed asked for. */
    fun pushPermission(granted: Boolean) {
        pushRefused = !granted
        reportPushPermission()
    }

    /**
     * Whether the app may post notifications as it stands now: read when the activity comes to the front, so a
     * change made in the system settings reaches the feed.
     */
    fun reportPushPermission() {
        val host = activity.get() ?: return
        val granted = Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU ||
            host.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED
        if (granted) pushRefused = false
        pushPermissionChanged(
            when {
                granted -> PushPermission.GRANTED
                pushRefused -> PushPermission.DENIED
                else -> PushPermission.NOT_ASKED
            }
        )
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

        // Why: Android does not say whether the person refused or was never asked; a refusal is held for the
        // process, across the activity being made again.
        @Volatile
        private var pushRefused = false
    }
}
