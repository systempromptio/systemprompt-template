package io.systemprompt.mobile

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import io.systemprompt.mobile.design.AppBottomBar
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.BottomBarItem

/** The tabs of the scripted instance's full build, as the shell draws them (Shell.kt): home and four features. */
enum class GalleryTab { Home, Chat, Runs, Approvals, Inbox }

/**
 * A gallery screen inside the chrome the app draws around every signed-in screen: the bottom bar, with [selected]
 * on, so a capture drawn from a snapshot matches the tour's capture of the same screen against the instance.
 */
@Composable
fun GalleryShell(selected: GalleryTab, content: @Composable () -> Unit) {
    Column {
        Box(modifier = Modifier.weight(1f)) { content() }
        AppBottomBar(items = tabs, selected = selected.ordinal, onSelect = {})
    }
}

private val tabs = listOf(
    BottomBarItem("Home", AppIcons.Home),
    BottomBarItem("Chat", AppIcons.Chat),
    BottomBarItem("Runs", AppIcons.Runs),
    BottomBarItem("Approvals", AppIcons.Approval),
    BottomBarItem("Inbox", AppIcons.Inbox)
)
