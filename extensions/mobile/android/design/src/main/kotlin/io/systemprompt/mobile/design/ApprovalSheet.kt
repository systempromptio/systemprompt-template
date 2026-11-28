package io.systemprompt.mobile.design

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier

/** The sheet an approval is decided in: the brand's top corners, a handle, and the content below it. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ApprovalSheet(onDismiss: () -> Unit, modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        modifier = modifier,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        shape = AppTheme.shapes.sheet.shape(),
        containerColor = MaterialTheme.colorScheme.surfaceContainerLow,
        contentColor = MaterialTheme.colorScheme.onSurface,
        dragHandle = { SheetHandle() }
    ) {
        Column(
            modifier = Modifier.padding(
                start = AppTheme.spacing.x5,
                end = AppTheme.spacing.x5,
                bottom = AppTheme.spacing.x6
            ),
            content = content
        )
    }
}

/** What an approval asks: who, what for, its status, and the two answers' labels. */
data class ApprovalRequest(
    val agentName: String,
    val title: String,
    val detail: String,
    val status: RunStatus,
    val statusLabel: String,
    val allowLabel: String,
    val denyLabel: String
)

/**
 * What an approval sheet holds: the request, and deny beside allow. Deny is never the filled button, so
 * allowing is a deliberate reach.
 */
@Composable
fun ApprovalSheetContent(
    request: ApprovalRequest,
    onAllow: () -> Unit,
    onDeny: () -> Unit,
    modifier: Modifier = Modifier
) {
    Column(modifier = modifier, verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3),
            verticalAlignment = Alignment.CenterVertically
        ) {
            AgentAvatar(name = request.agentName)
            Column(modifier = Modifier.weight(1f)) {
                Text(text = request.agentName, style = MaterialTheme.typography.labelMedium)
                Text(text = request.title, style = MaterialTheme.typography.titleLarge)
            }
        }
        StatusChip(status = request.status, label = request.statusLabel)
        Text(
            text = request.detail,
            style = MaterialTheme.typography.bodyLarge,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
        Row(horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
            AppButton(
                text = request.denyLabel,
                onClick = onDeny,
                variant = ButtonVariant.Secondary,
                modifier = Modifier.weight(1f)
            )
            AppButton(text = request.allowLabel, onClick = onAllow, modifier = Modifier.weight(1f))
        }
    }
}

@Composable
private fun SheetHandle() {
    Box(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = AppTheme.spacing.x3),
        contentAlignment = Alignment.Center
    ) {
        Box(
            modifier = Modifier
                .width(AppTheme.sizes.sheetHandleWidth)
                .height(AppTheme.sizes.sheetHandleHeight)
                .background(MaterialTheme.colorScheme.outline, AppTheme.shapes.small.shape())
        )
    }
}
