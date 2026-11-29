package io.systemprompt.mobile

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.height
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.FilterPill
import io.systemprompt.mobile.design.Spacing
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The runs list's filter pill (design FilterPill): drawn compact, at the height of its text, but touched at the
 * full 48dp target; its row stays clearly shorter than the list's Start a run button.
 */
@RunWith(AndroidJUnit4::class)
class FilterPillTouchTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun aFilterPillIsDrawnCompactAndTouchedAtTheFullTarget() {
        compose.setContent {
            AppTheme {
                Column {
                    AppButton(text = "Start a run", onClick = {}, modifier = Modifier.testTag(BUTTON))
                    Row(modifier = Modifier.testTag(ROW)) {
                        FilterPill("Idle", selected = false, onToggle = {}, modifier = Modifier.testTag(PILL))
                    }
                }
            }
        }
        val touch = compose.onNodeWithTag(PILL).fetchSemanticsNode().touchBoundsInRoot
        with(compose.density) {
            val high = touch.height.toDp()
            val wide = touch.width.toDp()
            assertTrue("the pill is touched $high high, under $TARGET", high >= TARGET)
            assertTrue("the pill is touched $wide wide, under $TARGET", wide >= TARGET)
        }
        val row = compose.onNodeWithTag(ROW).getUnclippedBoundsInRoot().height
        val button = compose.onNodeWithTag(BUTTON).getUnclippedBoundsInRoot().height
        assertTrue("the pill's row is $row, under the 48dp target it is touched at", row < TARGET)
        assertTrue("the pill's row ($row) is not clearly shorter than the button ($button)", row + MARGIN <= button)
    }

    private companion object {
        const val BUTTON = "button"
        const val ROW = "row"
        const val PILL = "pill"
        val TARGET = Spacing().touchTarget
        val MARGIN = Spacing().x3
    }
}
