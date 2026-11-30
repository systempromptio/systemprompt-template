package io.systemprompt.mobile

import android.animation.ValueAnimator
import android.content.Intent
import android.os.Build
import android.os.SystemClock
import android.provider.MediaStore
import android.system.Os
import android.util.Log
import android.view.Choreographer
import android.view.View
import dev.rune.RuneView

/**
 * What [MainActivity] does for the shell that Rune's activity does not at its pin: reduce motion reported
 * through the process environment, the system photo picker for a pick of images, and the accessibility tree
 * asked for after the first frames.
 */
internal object ActivityPlatform {
    private const val REDUCED_MOTION_ENV = "SYSTEMPROMPT_UI_REDUCED_MOTION"
    private const val IMAGE_TYPES = "image/"
    private const val IMAGE_TYPE = "image/*"
    private const val PRIME_AFTER_FRAMES = 3
    private const val PRIME_NUDGE_EVERY = 6
    private const val PRIME_GIVE_UP_FRAMES = 240

    /** Reports reduce motion to Rune through the process environment, and returns it. */
    fun publishReducedMotion(): Boolean {
        val reduced = !ValueAnimator.areAnimatorsEnabled()
        Os.setenv(REDUCED_MOTION_ENV, if (reduced) "1" else "0", true)
        return reduced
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
                val root = runeView.accessibilityNodeProvider?.createAccessibilityNodeInfo(View.NO_ID)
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
