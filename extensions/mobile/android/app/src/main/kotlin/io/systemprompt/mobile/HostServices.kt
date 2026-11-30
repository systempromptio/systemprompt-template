package io.systemprompt.mobile

import android.Manifest
import android.app.Activity
import android.content.Intent
import android.content.pm.PackageManager
import java.lang.ref.WeakReference
import kotlinx.coroutines.launch
import uniffi.systemprompt_mobile_app.DictationReport
import uniffi.systemprompt_mobile_app.DictationStop
import uniffi.systemprompt_mobile_app.PhoneServices
import uniffi.systemprompt_mobile_app.dictationChanged
import uniffi.systemprompt_mobile_app.pushTokenIssued

/**
 * The platform services the shell asks for, on the main thread: the camera's pairing-code scan
 * ([PairingScanActivity]), the platform recogniser ([Dictation], text only), and the push token from the
 * provider this build links ([PushTokens]). Each answers through the binding library's delivery functions.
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
    }
}
