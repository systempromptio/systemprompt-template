package io.systemprompt.mobile

import android.Manifest
import android.app.Activity
import android.content.pm.PackageManager
import android.os.Build
import java.lang.ref.WeakReference
import uniffi.systemprompt_mobile_app.PushPermission
import uniffi.systemprompt_mobile_app.pushPermissionChanged

/**
 * Android's permission to post notifications, reported to the feed: granted, refused, or never asked. The
 * activity is held weakly, as [HostServices] holds it.
 */
class PushPermissions(activity: Activity) {
    private val activity = WeakReference(activity)

    /** The answer to the notification permission the feed asked for. */
    fun answered(granted: Boolean) {
        refused = !granted
        report()
    }

    /**
     * Whether the app may post notifications as it stands now: read when the activity comes to the front, so a
     * change made in the system settings reaches the feed.
     */
    fun report() {
        val host = activity.get() ?: return
        val granted = Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU ||
            host.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED
        if (granted) refused = false
        pushPermissionChanged(
            when {
                granted -> PushPermission.GRANTED
                refused -> PushPermission.DENIED
                else -> PushPermission.NOT_ASKED
            }
        )
    }

    private companion object {
        // Why: Android does not say whether the person refused or was never asked; a refusal is held for the
        // process, across the activity being made again.
        @Volatile
        private var refused = false
    }
}
