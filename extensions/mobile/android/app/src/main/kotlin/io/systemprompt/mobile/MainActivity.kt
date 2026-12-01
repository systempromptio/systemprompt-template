package io.systemprompt.mobile

import android.content.Intent
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.database.ContentObserver
import android.os.Bundle
import android.os.SystemClock
import android.system.Os
import dev.rune.RuneActivity
import kotlinx.coroutines.launch
import uniffi.systemprompt_mobile_app.browserReturned
import uniffi.systemprompt_mobile_app.installPhoneServices
import uniffi.systemprompt_mobile_app.launchSignIn
import uniffi.systemprompt_mobile_app.routeOpened

/**
 * The single activity: Rune's own, drawing the phone shell from the one native library, plus what the shell
 * needs that Rune's activity does not do at its pin.
 *
 * - The sign-in options are recorded before the shell starts; the shell runs the one sign-in and restores the
 *   last session from the Keystore-sealed store itself. On a first start a debug build's launch arguments sign
 *   in through the shell's own steps.
 * - The platform services ([HostServices]) are handed to the library; a notification's route and the browser
 *   sign-in's redirect are passed on from every intent.
 * - Reduce motion and the font scale: Rune reads neither on Android, so the activity reports them through the
 *   process environment before the view is made, and reduce motion again on every resume and on every change
 *   of the animator scale while it is in front. A font scale change makes the activity again, and the new
 *   view reads the new scale.
 * - The system bars: Rune draws edge to edge under transparent bars; their icons follow the appearance.
 * - A photo pick (every type an image) opens the system photo picker where the device has one.
 * - Accessibility at launch: Rune builds its tree only once a client asks for the root node, so the activity
 *   asks itself after the first frames and has Rune draw again until the tree is built.
 */
class MainActivity : RuneActivity() {
    private val holder: AppHolder get() = (application as MobileApplication).holder
    private val createdAt = SystemClock.uptimeMillis()
    private var resumed = false
    private lateinit var services: HostServices
    private var motion: ContentObserver? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        ActivityPlatform.publishReducedMotion(this)
        Os.setenv(TEXT_SCALE_ENV, resources.configuration.fontScale.toString(), true)
        val arguments = readLaunchArguments { intent.getStringExtra(it) }
        arguments?.appVersion?.let { holder.reportVersion(it) }
        holder.recordSignInOptions(arguments?.managed() ?: holder.managedConfiguration())
        if (holder.claimStart()) start(arguments)
        services = HostServices(this)
        installPhoneServices(services)
        super.onCreate(savedInstanceState)
        ActivityPlatform.followSystemBars(this, resources.configuration)
        if (savedInstanceState == null) receive(intent)
        ActivityPlatform.primeAccessibilityAfterFirstFrames(runeView, createdAt) { resumed }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        receive(intent)
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        ActivityPlatform.followSystemBars(this, newConfig)
    }

    override fun onResume() {
        val reduced = ActivityPlatform.publishReducedMotion(this)
        super.onResume()
        resumed = true
        holder.attach(this)
        nativeReducedMotion(reduced)
        motion = ActivityPlatform.watchReducedMotion(this) { nativeReducedMotion(it) }
        services.reportPushPermission()
    }

    override fun onPause() {
        resumed = false
        holder.attach(null)
        motion?.let { contentResolver.unregisterContentObserver(it) }
        motion = null
        super.onPause()
    }

    override fun onDestroy() {
        services.release()
        super.onDestroy()
    }

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<out String>, grantResults: IntArray) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        val granted = grantResults.firstOrNull() == PackageManager.PERMISSION_GRANTED
        when (requestCode) {
            HostServices.DICTATION_PERMISSION -> services.dictationPermission(granted)
            HostServices.PUSH_PERMISSION -> services.pushPermission(granted)
        }
    }

    override fun launchDocumentPicker(requestId: Long, intent: Intent) {
        super.launchDocumentPicker(requestId, ActivityPlatform.systemPicker(intent))
    }

    private fun receive(intent: Intent) {
        val data = intent.data?.toString()
        if (data != null && data.startsWith(holder.redirect)) browserReturned(data)
        intent.getStringExtra(EXTRA_ROUTE)?.let { routeOpened(it) }
    }

    /**
     * What a debug build's launch arguments ask of the process once, however often the activity is created:
     * sign in to their instance through the shell's own steps, and trust the first manifest key when asked.
     */
    private fun start(arguments: LaunchArguments?) {
        val instance = arguments?.instance ?: return
        launchSignIn(instance, arguments.pairing, arguments.pairingCode)
        if (arguments.trustFirstKey) holder.processScope.launch { trustFirstKey(holder.app) }
    }

    private external fun nativeReducedMotion(reduced: Boolean)

    companion object {
        /** The intent extra a notification names the route it opens with. */
        const val EXTRA_ROUTE = "io.systemprompt.mobile.extra.ROUTE"

        internal const val TAG = "MobileHost"
        private const val TEXT_SCALE_ENV = "RUNE_TEXT_SCALE"
    }
}
