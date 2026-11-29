package io.systemprompt.mobile

import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import org.junit.rules.ExternalResource

/**
 * The app as installed, before the activity starts: no remembered instance, no pinned key and no sealed
 * credential (every file the app keeps is removed). The process is new for every test (the orchestrator), so
 * nothing of the shared library is in memory yet.
 */
class CleanSlate : ExternalResource() {
    override fun before() = wipe()

    companion object {
        private const val TASK_POLLS = 50
        private const val TASK_POLL_MILLIS = 100L

        fun wipe() {
            val instrumentation = InstrumentationRegistry.getInstrumentation()
            val context = instrumentation.targetContext
            // Why: the shared emulator turns its screen off between long runs; an activity started behind a
            // dark screen or the keyguard is never resumed, and the test would find nothing drawn.
            listOf("input keyevent KEYCODE_WAKEUP", "wm dismiss-keyguard").forEach {
                instrumentation.uiAutomation.executeShellCommand(it).close()
            }
            // Why: MainActivity is singleTask; a task a previous test left behind would take the next launch
            // into the background.
            val activities = context.getSystemService(android.app.ActivityManager::class.java)
            activities.appTasks.forEach { it.finishAndRemoveTask() }
            repeat(TASK_POLLS) { if (activities.appTasks.isNotEmpty()) Thread.sleep(TASK_POLL_MILLIS) }
            // Why: the application (already created in this process) may have read the preferences into
            // memory; they are cleared through the API as well as on disk.
            context.getSharedPreferences("shell", android.content.Context.MODE_PRIVATE).edit().clear().commit()
            // Why: the shared library keeps its sealed credential and pins under the app's data directory
            // (not only filesDir); everything the app wrote there goes, the code caches stay.
            File(context.applicationInfo.dataDir).listFiles()
                ?.filterNot { it.name == "lib" || it.name == "code_cache" }
                ?.forEach { child -> child.listFiles()?.forEach { it.deleteRecursively() } }
        }

        /** Replaces every pinned instance key with [text] (a valid other key, or garbage). */
        fun pin(text: String) {
            val pins = File(InstrumentationRegistry.getInstrumentation().targetContext.filesDir, "key-pins")
            val files = pins.listFiles().orEmpty().filter { it.extension == "pin" }
            check(files.isNotEmpty()) { "the app has pinned no key" }
            files.forEach { it.writeText(text) }
        }
    }
}
