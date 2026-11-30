package io.systemprompt.mobile

import android.animation.ValueAnimator
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import android.os.SystemClock
import android.provider.MediaStore
import android.system.Os
import android.util.Log
import android.view.Choreographer
import android.view.View
import dev.rune.RuneActivity
import kotlinx.coroutines.launch
import uniffi.systemprompt_mobile.ManagedConfig
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile.SignInStep
import uniffi.systemprompt_mobile_app.installPhoneServices
import uniffi.systemprompt_mobile_app.routeOpened

/**
 * The single activity: Rune's own, drawing the phone shell from the one native library, plus what the shell
 * needs that Rune's activity does not do at its pin.
 *
 * - The sign-in is opened, and on a first start restored or signed in from the debug launch arguments, before
 *   the shell starts, so the shell watches it from its first frame.
 * - The platform services ([HostServices]) are handed to the library; a notification's route and the browser
 *   sign-in's redirect are passed on from every intent.
 * - Reduce motion and the font scale: Rune reads neither on Android, so the activity reports them through the
 *   process environment before the view is made, and reduce motion again on every resume. A font scale
 *   change makes the activity again, and the new view reads the new scale.
 * - A photo pick (every type an image) opens the system photo picker where the device has one.
 * - Accessibility at launch: Rune builds its tree only once a client asks for the root node, so the activity
 *   asks itself after the first frames and has Rune draw again until the tree is built.
 */
class MainActivity : RuneActivity() {
    private val holder: AppHolder get() = (application as MobileApplication).holder
    private val createdAt = SystemClock.uptimeMillis()
    private var resumed = false
    private lateinit var services: HostServices
    private var managed: ManagedConfig? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        publishReducedMotion()
        Os.setenv(TEXT_SCALE_ENV, resources.configuration.fontScale.toString(), true)
        val arguments = readLaunchArguments { intent.getStringExtra(it) }
        arguments?.appVersion?.let { holder.reportVersion(it) }
        managed = arguments?.managed() ?: holder.managedConfiguration()
        holder.signIn(managed)
        if (holder.claimStart()) start(arguments)
        services = HostServices(this)
        installPhoneServices(services)
        super.onCreate(savedInstanceState)
        if (savedInstanceState == null) receive(intent)
        primeAccessibilityAfterFirstFrames()
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        receive(intent)
    }

    override fun onResume() {
        val reduced = publishReducedMotion()
        super.onResume()
        resumed = true
        holder.attach(this)
        nativeReducedMotion(reduced)
    }

    override fun onPause() {
        resumed = false
        holder.attach(null)
        super.onPause()
    }

    override fun onDestroy() {
        services.release()
        super.onDestroy()
    }

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<out String>, grantResults: IntArray) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (requestCode == HostServices.DICTATION_PERMISSION) {
            services.dictationPermission(grantResults.firstOrNull() == PackageManager.PERMISSION_GRANTED)
        }
    }

    override fun launchDocumentPicker(requestId: Long, intent: Intent) {
        super.launchDocumentPicker(requestId, systemPicker(intent))
    }

    // Why: Rune asks for every pick with the documents UI; a pick of images alone is the system photo
    // picker's, which hands back the same content URIs.
    private fun systemPicker(intent: Intent): Intent {
        val types = intent.getStringArrayExtra(Intent.EXTRA_MIME_TYPES)?.toList() ?: listOfNotNull(intent.type)
        val photos = intent.action == Intent.ACTION_OPEN_DOCUMENT &&
            types.isNotEmpty() &&
            types.all { it.startsWith(IMAGE_TYPES) }
        if (!photos || Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return intent
        return Intent(MediaStore.ACTION_PICK_IMAGES).apply {
            type = IMAGE_TYPE
            if (intent.getBooleanExtra(Intent.EXTRA_ALLOW_MULTIPLE, false)) {
                putExtra(MediaStore.EXTRA_PICK_IMAGES_MAX, MediaStore.getPickImagesMaxLimit())
            }
        }
    }

    private fun receive(intent: Intent) {
        val data = intent.data?.toString()
        if (data != null && data.startsWith(holder.redirect)) {
            val signIn = holder.signIn(managed) ?: return
            holder.processScope.launch {
                try {
                    signIn.browserRedirect(data)
                } catch (error: MobileException) {
                    Log.w(TAG, "the browser sign-in's redirect was refused: $error")
                }
            }
        }
        intent.getStringExtra(EXTRA_ROUTE)?.let { routeOpened(it) }
    }

    /**
     * The first thing the sign-in does in this process (once, however often the activity is created):
     * restore the sealed credential of the last instance, or, when a debug build was started with launch
     * arguments, sign in with them.
     */
    private fun start(arguments: LaunchArguments?) {
        val machine = holder.signIn(managed) ?: return
        if (machine.state().step != SignInStep.EnterAddress) return
        val last = holder.lastInstance
        holder.processScope.launch {
            try {
                when {
                    arguments?.instance != null -> {
                        signInWith(machine, arguments)
                        if (arguments.trustFirstKey) trustFirstKey(holder.app)
                    }
                    last != null -> machine.restore(last)
                }
            } catch (error: MobileException) {
                // Why: a refused plain-HTTP address is thrown, not reported in the sign-in state.
                Log.w(TAG, "the sign-in could not start: $error")
            }
        }
    }

    private fun publishReducedMotion(): Boolean {
        val reduced = !ValueAnimator.areAnimatorsEnabled()
        Os.setenv(REDUCED_MOTION_ENV, if (reduced) "1" else "0", true)
        return reduced
    }

    private external fun nativeReducedMotion(reduced: Boolean)

    private fun primeAccessibilityAfterFirstFrames() {
        val choreographer = Choreographer.getInstance()
        var frames = 0
        var nudges = 0
        val callback = object : Choreographer.FrameCallback {
            override fun doFrame(frameTimeNanos: Long) {
                if (runeView.holder.surface?.isValid == true) frames += 1
                if (frames < PRIME_AFTER_FRAMES) {
                    choreographer.postFrameCallback(this)
                    return
                }
                val root = runeView.accessibilityNodeProvider?.createAccessibilityNodeInfo(View.NO_ID)
                val children = root?.childCount ?: 0
                if (children > 0 || frames >= PRIME_GIVE_UP_FRAMES) {
                    val ms = SystemClock.uptimeMillis() - createdAt
                    Log.i(
                        TAG,
                        "accessibility tree: $children root children after $frames frames, $nudges nudges, $ms ms"
                    )
                    return
                }
                if (frames % PRIME_NUDGE_EVERY == 0 && resumed) {
                    nudges += 1
                    runeView.onPause()
                    runeView.onResume()
                }
                choreographer.postFrameCallback(this)
            }
        }
        choreographer.postFrameCallback(callback)
    }

    companion object {
        /** The intent extra a notification names the route it opens with. */
        const val EXTRA_ROUTE = "io.systemprompt.mobile.extra.ROUTE"

        private const val TAG = "MobileHost"
        private const val REDUCED_MOTION_ENV = "SYSTEMPROMPT_UI_REDUCED_MOTION"
        private const val TEXT_SCALE_ENV = "RUNE_TEXT_SCALE"
        private const val IMAGE_TYPES = "image/"
        private const val IMAGE_TYPE = "image/*"
        private const val PRIME_AFTER_FRAMES = 3
        private const val PRIME_NUDGE_EVERY = 6
        private const val PRIME_GIVE_UP_FRAMES = 240
    }
}
