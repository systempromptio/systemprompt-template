package io.systemprompt.mobile.design

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

/**
 * Every component in every state it has, in one theme: the design directory's preview surface. A preview
 * host (the IDE's preview, a screenshot test) draws it once with [darkTheme] false and once with it true.
 */
@Composable
fun DesignCatalogue(darkTheme: Boolean, modifier: Modifier = Modifier) {
    AppTheme(darkTheme = darkTheme) {
        Surface(modifier = modifier, color = MaterialTheme.colorScheme.surface) {
            Column(
                modifier = Modifier
                    .verticalScroll(rememberScrollState())
                    .padding(AppTheme.spacing.x5),
                verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x6)
            ) {
                AppTopBar(
                    title = "Runs",
                    subtitle = "Enterprise Demo",
                    navigation = IconAction(icon = AppIcons.Close, label = "Close", onClick = {})
                )
                CatalogueButtons()
                CatalogueFields()
                CatalogueRows()
                CatalogueStatus()
                CatalogueStates()
                CatalogueMessages()
                Notice(tone = NoticeTone.Info, title = "Managed", body = "Your organisation set the instance.")
                Notice(tone = NoticeTone.Critical, title = "Key changed", body = "Do not continue unless expected.")
                Fingerprint(label = "Offered key", value = "SHA256:3f9a 1c2e 77b0", critical = true)
                ApprovalSheetContent(
                    request = ApprovalRequest(
                        agentName = "Developer agent",
                        title = "Run a shell command",
                        detail = "The agent asks to run the test suite in the workspace.",
                        status = RunStatus.Waiting,
                        statusLabel = "Waiting for you",
                        allowLabel = "Allow",
                        denyLabel = "Deny"
                    ),
                    onAllow = {},
                    onDeny = {}
                )
                AppBottomBar(
                    items = listOf(
                        BottomBarItem("Home", AppIcons.Home),
                        BottomBarItem("Chat", AppIcons.Chat),
                        BottomBarItem("Runs", AppIcons.Runs),
                        BottomBarItem("Inbox", AppIcons.Inbox)
                    ),
                    selected = 2,
                    onSelect = {}
                )
            }
        }
    }
}

@Composable
private fun CatalogueButtons() {
    Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
        SectionHeader(title = "Buttons")
        AppButton(text = "Find instance", onClick = {}, modifier = Modifier.fillMaxWidth())
        AppButton(
            text = "Finding",
            onClick = {},
            modifier = Modifier.fillMaxWidth(),
            options = ButtonOptions(loading = true)
        )
        Row(horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
            AppButton(text = "Deny", onClick = {}, variant = ButtonVariant.Secondary)
            AppButton(text = "Details", onClick = {}, variant = ButtonVariant.Text)
            AppButton(text = "Off", onClick = {}, options = ButtonOptions(enabled = false))
        }
    }
}

@Composable
private fun CatalogueFields() {
    Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)) {
        SectionHeader(title = "Fields")
        AppTextField(
            value = "",
            onValueChange = {},
            label = "Instance address",
            options = FieldOptions(placeholder = "https://", helper = "Its origin")
        )
        AppTextField(
            value = "demo",
            onValueChange = {},
            label = "Instance address",
            options = FieldOptions(error = "That is not an address.")
        )
    }
}

@Composable
private fun CatalogueRows() {
    AppCard(contentPadding = PaddingValues(horizontal = AppTheme.spacing.x4)) {
        ListRow(
            title = "Android app",
            details = RowDetails(supporting = "Play store", leadingIcon = AppIcons.Phone, chevron = true),
            onClick = {}
        )
        HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
        ListRow(
            title = "Developer agent",
            details = RowDetails(supporting = "Last run 4 minutes ago", trailingMeta = "12"),
            leading = { AgentAvatar(name = "Developer agent") }
        )
    }
}

@Composable
private fun CatalogueStatus() {
    Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
        Row(horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)) {
            RunStatus.entries.forEach { StatusChip(status = it, label = it.name) }
        }
        Banner(tone = BannerTone.Offline, message = "You are offline. Changes wait until you reconnect.")
        Banner(tone = BannerTone.SyncError, message = "The last sync failed.", action = UiAction("Retry") {})
    }
}

@Composable
private fun CatalogueMessages() {
    Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)) {
        SectionHeader(title = "Messages")
        MessageBubble(text = "Tidy the README.", side = BubbleSide.Mine, label = "You")
        MessageBubble(
            text = "Reading it now.",
            side = BubbleSide.Theirs,
            label = "Developer agent",
            footer = "Still arriving"
        )
        AppTextField(
            value = "",
            onValueChange = {},
            label = "Message",
            options = FieldOptions(placeholder = "Write to the agent", maxLines = 4, labelVisible = false)
        )
    }
}

@Composable
private fun CatalogueStates() {
    Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)) {
        EmptyState(
            icon = AppIcons.Inbox,
            title = "Nothing here yet",
            body = "New messages land here.",
            action = UiAction("Refresh") {}
        )
        LoadingSkeleton()
        ErrorState(
            title = "Could not load runs",
            body = "The instance did not answer.",
            retry = UiAction("Try again") {
            }
        )
    }
}
