package io.systemprompt.mobile

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.content.res.Configuration
import android.database.ContentObserver
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.provider.MediaStore
import android.provider.Settings
import android.system.Os
import android.util.Log
import android.view.Choreographer
import android.view.View
import android.view.WindowInsetsController
import android.view.WindowManager
import dev.rune.RuneView

/**
 * What [MainActivity] does for the shell that Rune's activity does not at its pin: reduce motion reported
 * through the process environment and followed while the activity is in front, system bar icons that suit
 * the appearance, the system photo picker for a pick of images, and the accessibility tree asked for after
 * the first frames.
 */
internal object ActivityPlatform {
    private const val REDUCED_MOTION_ENV = "SYSTEMPROMPT_UI_REDUCED_MOTION"
    private const val IMAGE_TYPES = "image/"
    private const val IMAGE_TYPE = "image/*"
    private const val PRIME_AFTER_FRAMES = 3
    private const val PRIME_NUDGE_EVERY = 6
    private const val PRIME_GIVE_UP_FRAMES = 240

    /** Reports reduce motion to Rune through the process environment, and returns it. */
    fun publishReducedMotion(context: Context): Boolean {
        val reduced = animationsOff(context)
        Os.setenv(REDUCED_MOTION_ENV, if (reduced) "1" else "0", true)
        return reduced
    }

    /**
     * Calls [changed] with reduce motion, already published, each time the animator scale changes, until the
     * returned observer is unregistered.
     */
    fun watchReducedMotion(context: Context, changed: (Boolean) -> Unit): ContentObserver {
        val observer = object : ContentObserver(Handler(Looper.getMainLooper())) {
            override fun onChange(selfChange: Boolean) = changed(publishReducedMotion(context))
        }
        context.contentResolver.registerContentObserver(
            Settings.Global.getUriFor(Settings.Global.ANIMATOR_DURATION_SCALE),
            false,
            observer
        )
        return observer
    }

    // Why: "Remove animations" and the developer options both set this scale. It is read from the setting
    // itself because the process's cached copy can lag a change made while the activity is in front.
    private fun animationsOff(context: Context): Boolean =
        Settings.Global.getFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f

    /**
     * Dark bar icons over the light appearance and light ones over the dark, with the window drawn into a
     * short-edge cutout so Rune's insets carry it. Called after Rune's edge-to-edge setup and on every
     * configuration change: the activity keeps itself across a change of appearance, so the theme's value at
     * creation goes stale, and below Android 11 Rune's layout flags replace the ones the theme set.
     */
    fun followSystemBars(activity: Activity, configuration: Configuration) {
        val dark = (configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES
        val window = activity.window
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            window.attributes = window.attributes.apply {
                layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
            }
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            val light = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS or
                WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
            window.insetsController?.setSystemBarsAppearance(if (dark) 0 else light, light)
        } else {
            legacyBarIcons(window.decorView, dark)
        }
    }

    // Why: before Android 11 the bar icons are set only through the deprecated visibility flags.
    @Suppress("DEPRECATION")
    private fun legacyBarIcons(decor: View, dark: Boolean) {
        var light = View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O_MR1) {
            light = light or View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR
        }
        val flags = decor.systemUiVisibility
        decor.systemUiVisibility = if (dark) flags and light.inv() else flags or light
    }

    // Why: Rune asks for every pick with the documents UI; a pick of images alone is the system photo
    // picker's, which hands back the same content URIs.
    fun systemPicker(intent: Intent): Intent {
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

    /**
     * Asks [runeView] for its accessibility root after the first frames, and has it draw again while the
     * activity is [resumed] until the tree is built. [createdAt] is when the activity was made.
     */
    fun primeAccessibilityAfterFirstFrames(runeView: RuneView, createdAt: Long, resumed: () -> Boolean) {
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
                val root = runeView.accessibilityNodeProvider.createAccessibilityNodeInfo(View.NO_ID)
                val children = root?.childCount ?: 0
                if (children > 0 || frames >= PRIME_GIVE_UP_FRAMES) {
                    val ms = SystemClock.uptimeMillis() - createdAt
                    Log.i(
                        MainActivity.TAG,
                        "accessibility tree: $children root children after $frames frames, $nudges nudges, $ms ms"
                    )
                    return
                }
                if (frames % PRIME_NUDGE_EVERY == 0 && resumed()) {
                    nudges += 1
                    runeView.onPause()
                    runeView.onResume()
                }
                choreographer.postFrameCallback(this)
            }
        }
        choreographer.postFrameCallback(callback)
    }
}
