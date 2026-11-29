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
        fun wipe() {
            val context = InstrumentationRegistry.getInstrumentation().targetContext
            context.filesDir.listFiles()?.forEach { it.deleteRecursively() }
            File(context.applicationInfo.dataDir, "shared_prefs").deleteRecursively()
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
