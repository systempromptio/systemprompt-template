package io.systemprompt.mobile

import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.systemprompt.mobile.feature.signin.InstanceScreenTags
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * Discovery end to end: an address typed into the screen is read by the shared
 * Rust library from core's scripted instance on the host
 * (scripts/mobile/scripted-instance.sh), and the screen shows the name the
 * instance gives. The runner argument `instance` says where it listens; the
 * default is the scripted instance as an emulator reaches it.
 */
@RunWith(AndroidJUnit4::class)
class InstanceDiscoveryTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun anAddressTypedInFindsTheScriptedInstance() {
        compose.onNodeWithTag(InstanceScreenTags.ADDRESS).performTextInput(TestInstance.address)
        compose.onNodeWithTag(InstanceScreenTags.DISCOVER).performClick()
        compose.waitUntil(DISCOVERY_TIMEOUT_MILLIS) {
            compose.onAllNodesWithTag(InstanceScreenTags.DISPLAY_NAME).fetchSemanticsNodes().isNotEmpty() ||
                compose.onAllNodesWithTag(InstanceScreenTags.ERROR).fetchSemanticsNodes().isNotEmpty()
        }

        compose.onNodeWithTag(InstanceScreenTags.DISPLAY_NAME).assertTextEquals(TestInstance.DISPLAY_NAME)
    }

    private companion object {
        const val DISCOVERY_TIMEOUT_MILLIS = 30_000L
    }
}
