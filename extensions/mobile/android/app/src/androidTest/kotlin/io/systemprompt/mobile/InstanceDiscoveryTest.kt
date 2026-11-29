package io.systemprompt.mobile

import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.systemprompt.mobile.feature.signin.InstanceScreenTags
import io.systemprompt.mobile.feature.signin.SignInTags
import org.junit.After
import org.junit.Rule
import org.junit.Test
import org.junit.rules.RuleChain
import org.junit.runner.RunWith

/**
 * Discovery end to end: an address typed into the screen is read by the shared
 * Rust library from core's scripted instance on the host
 * (scripts/mobile/scripted-instance.sh), and the sign-in options show the name
 * the instance gives. The runner argument `instance` says where it listens.
 */
@RunWith(AndroidJUnit4::class)
class InstanceDiscoveryTest {
    private val compose = createEmptyComposeRule()
    private val robot = ShellRobot(compose)

    @get:Rule
    val rules: RuleChain = RuleChain.outerRule(CleanSlate()).around(compose)

    @After
    fun close() = robot.close()

    @Test
    fun anAddressTypedInFindsTheScriptedInstance() {
        robot.launch()
        robot.await(InstanceScreenTags.ADDRESS).performTextInput(TestInstance.address)
        robot.await(InstanceScreenTags.DISCOVER).performClick()
        robot.await(SignInTags.INSTANCE_NAME).assertTextEquals(TestInstance.DISPLAY_NAME)
    }
}
