package io.systemprompt.ui.spike

import android.animation.ValueAnimator
import android.annotation.TargetApi
import android.graphics.Rect
import android.os.Build
import android.os.Bundle
import android.os.SystemClock
import android.system.Os
import android.util.Log
import android.view.Choreographer
import android.view.View
import android.window.BackEvent
import android.window.OnBackAnimationCallback
import android.window.OnBackInvokedDispatcher
import dev.rune.RuneActivity

/**
 * The spike's activity: Rune's own, plus what the spike needs that Rune's
 * activity does not do at the pin.
 *
 * - Accessibility at launch: Rune builds its tree only once an accessibility
 *   client asks for the root node, answers that first request with an empty
 *   placeholder, and builds the tree on the next frame that finds its runtime
 *   made. Once the surface is up this activity asks for the root node itself,
 *   then, while the root still has no children, pauses and resumes the view so
 *   Rune draws one more frame, so the tree is built and live before TalkBack
 *   or uiautomator look.
 * - Reduce motion: Rune does not read the device setting on Android, so this
 *   activity reports it through the process environment before the library
 *   loads, and on every resume through nativeReducedMotion, which updates the
 *   app state so the view runs again.
 * - Predictive back probe: on Android 14 and later it registers an
 *   [OnBackAnimationCallback] that logs the system's back progress (tag
 *   SpikeBack) and hands the final back to Rune as Rune's own callback does.
 *   Rune has no way to receive the progress, so the view cannot draw it.
 * - It excludes a band of the left edge from the system back gesture, so the
 *   detail page's edge drag reaches Rune there.
 */
class SpikeActivity : RuneActivity() {

    private val createdAt = SystemClock.uptimeMillis()
    private var resumed = false

    override fun onCreate(savedInstanceState: Bundle?) {
        publishReducedMotion()
        super.onCreate(savedInstanceState)
        if (Build.VERSION.SDK_INT >= 34) {
            registerBackProbe()
        }
        runeView.addOnLayoutChangeListener { view, _, _, _, _, _, _, _, _ ->
            excludeEdgeBand(view)
        }
        primeAccessibilityAfterFirstFrames()
    }

    override fun onResume() {
        val reduced = publishReducedMotion()
        super.onResume()
        resumed = true
        nativeReducedMotion(reduced)
    }

    override fun onPause() {
        resumed = false
        super.onPause()
    }

    private fun publishReducedMotion(): Boolean {
        val reduced = !ValueAnimator.areAnimatorsEnabled()
        Os.setenv(REDUCED_MOTION_ENV, if (reduced) "1" else "0", true)
        Log.i(TAG, "reduced motion reported: " + reduced)
        return reduced
    }

    private external fun nativeReducedMotion(reduced: Boolean)

    private fun primeAccessibilityAfterFirstFrames() {
        val choreographer = Choreographer.getInstance()
        var frames = 0
        var nudges = 0
        val callback = object : Choreographer.FrameCallback {
            override fun doFrame(frameTimeNanos: Long) {
                if (runeView.holder.surface?.isValid == true) {
                    frames += 1
                }
                if (frames < PRIME_AFTER_FRAMES) {
                    choreographer.postFrameCallback(this)
                    return
                }
                val root = runeView.accessibilityNodeProvider?.createAccessibilityNodeInfo(View.NO_ID)
                val children = root?.childCount ?: 0
                val ms = SystemClock.uptimeMillis() - createdAt
                if (children > 0 || frames >= PRIME_GIVE_UP_FRAMES) {
                    Log.i(TAG, "accessibility tree has " + children + " root children after " + frames +
                        " surface frames, " + nudges + " nudges, " + ms + " ms from onCreate")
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


    private fun excludeEdgeBand(view: View) {
        val density = resources.displayMetrics.density
        val band = (EXCLUDED_BAND_DP * density).toInt()
        val width = (EDGE_WIDTH_DP * density).toInt()
        val top = (view.height - band) / 2
        view.systemGestureExclusionRects = listOf(Rect(0, top, width, top + band))
    }

    @TargetApi(34)
    private fun registerBackProbe() {
        val probe = object : OnBackAnimationCallback {
            override fun onBackStarted(backEvent: BackEvent) {
                Log.i(BACK_TAG, "started edge=" + backEvent.swipeEdge + " progress=" + backEvent.progress)
            }

            override fun onBackProgressed(backEvent: BackEvent) {
                Log.i(BACK_TAG, "progress=" + backEvent.progress + " x=" + backEvent.touchX)
            }

            override fun onBackCancelled() {
                Log.i(BACK_TAG, "cancelled")
            }

            override fun onBackInvoked() {
                val consumed = runeView.handleBack()
                Log.i(BACK_TAG, "invoked, rune consumed=" + consumed)
                if (!consumed) {
                    onUnhandledBack()
                }
            }
        }
        onBackInvokedDispatcher.registerOnBackInvokedCallback(
            OnBackInvokedDispatcher.PRIORITY_DEFAULT,
            probe,
        )
    }

    private companion object {
        const val TAG = "SpikeHost"
        const val BACK_TAG = "SpikeBack"
        const val REDUCED_MOTION_ENV = "SYSTEMPROMPT_UI_REDUCED_MOTION"
        const val PRIME_AFTER_FRAMES = 3
        const val PRIME_NUDGE_EVERY = 6
        const val PRIME_GIVE_UP_FRAMES = 240
        const val EDGE_WIDTH_DP = 24f
        const val EXCLUDED_BAND_DP = 200f
    }
}
