package io.systemprompt.mobile.feature.inbox

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.ListRow
import io.systemprompt.mobile.design.RowDetails
import io.systemprompt.mobile.design.RunStatus
import io.systemprompt.mobile.design.StatusChip

/**
 * One notification: its title, its body, who it is from and when, and what the library says about it (unread,
 * waiting on the person, several events folded into one, held for quiet hours, escalated). The whole row is one
 * touch target that opens it; read rows are drawn quieter.
 */
@Composable
internal fun NotificationItem(row: NotificationRow, onOpen: (String) -> Unit) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = AppTheme.spacing.x4)
    ) {
        ListRow(
            title = row.title,
            details = RowDetails(
                supporting = row.body,
                secondarySupporting = stringResource(R.string.inbox_row_meta, row.sender.text(), formatMinute(row.at)),
                leadingIcon = AppIcons.Inbox,
                chevron = true,
                muted = !row.unread
            ),
            onClick = { onOpen(row.id) },
            modifier = Modifier.testTag(InboxTags.row(row.id))
        )
        RowFacts(row)
    }
}

/** The chips under a row, which wrap at a large text size instead of clipping. */
@Composable
private fun RowFacts(row: NotificationRow) {
    val facts = listOf(row.unread, row.needsYou, row.events != null, row.heldUntil != null, row.escalation != null)
    if (facts.none { it }) return
    FlowRow(
        modifier = Modifier.padding(start = AppTheme.sizes.avatar + AppTheme.spacing.x3, bottom = AppTheme.spacing.x3),
        horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2),
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)
    ) {
        if (row.unread) {
            StatusChip(
                status = RunStatus.Running,
                label = stringResource(R.string.inbox_unread),
                modifier = Modifier.testTag(InboxTags.unread(row.id))
            )
        }
        if (row.needsYou) StatusChip(status = RunStatus.Waiting, label = stringResource(R.string.inbox_needs_you))
        row.events?.let {
            StatusChip(status = RunStatus.Succeeded, label = pluralStringResource(R.plurals.inbox_events, it, it))
        }
        row.heldUntil?.let {
            StatusChip(
                status = RunStatus.Waiting,
                label = stringResource(R.string.inbox_held_until, formatMinute(it))
            )
        }
        row.escalation?.let {
            Text(
                text = stringResource(R.string.inbox_escalated, it),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
        }
    }
}
