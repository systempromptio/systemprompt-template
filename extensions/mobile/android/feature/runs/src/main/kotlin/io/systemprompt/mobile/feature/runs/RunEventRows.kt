package io.systemprompt.mobile.feature.runs

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppIconButton
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTextField
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.AppTopBar
import io.systemprompt.mobile.design.Banner
import io.systemprompt.mobile.design.BannerTone
import io.systemprompt.mobile.design.ButtonOptions
import io.systemprompt.mobile.design.ButtonVariant
import io.systemprompt.mobile.design.EmptyState
import io.systemprompt.mobile.design.ErrorState
import io.systemprompt.mobile.design.FieldOptions
import io.systemprompt.mobile.design.IconAction
import io.systemprompt.mobile.design.ListRow
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.design.Notice
import io.systemprompt.mobile.design.NoticeTone
import io.systemprompt.mobile.design.RowDetails
import io.systemprompt.mobile.design.SegmentedTabs
import io.systemprompt.mobile.design.ServedText
import io.systemprompt.mobile.design.StatusChip
import io.systemprompt.mobile.design.UiAction
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.RunDetailSnapshot
import uniffi.systemprompt_mobile.SessionEvent
import uniffi.systemprompt_mobile.SessionState
import uniffi.systemprompt_mobile.SessionSummary
import uniffi.systemprompt_mobile.StreamPhase

@Composable
internal fun StreamRow(stream: StreamPhase, modifier: Modifier = Modifier) {
    val look = stream.look()
    Column(
        modifier = modifier.testTag(RunsTags.STREAM),
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)
        ) {
            Text(
                text = stringResource(R.string.runs_stream_label),
                style = MaterialTheme.typography.labelLarge,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
            StatusChip(
                status = look.status,
                label = stringResource(look.label),
                modifier = Modifier.testTag(RunsTags.stream(stream))
            )
        }
        val explanation = when (stream) {
            StreamPhase.Paused -> stringResource(R.string.runs_stream_paused_body)

            is StreamPhase.Reconnecting ->
                stringResource(R.string.runs_stream_reconnecting_body, stream.attempt.toInt())

            is StreamPhase.Failed -> faultText(stream.fault)

            else -> null
        }
        explanation?.let {
            Text(
                text = it,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
        }
    }
}

@Composable
internal fun EmptyTab(tab: RunTab, snapshot: RunDetailSnapshot) {
    val waiting = snapshot.stream is StreamPhase.Connecting ||
        snapshot.stream is StreamPhase.Reconnecting ||
        snapshot.stream is StreamPhase.Live
    EmptyState(
        icon = if (tab == RunTab.Events) AppIcons.Runs else AppIcons.Document,
        title = stringResource(
            if (tab ==
                RunTab.Events
            ) {
                R.string.runs_events_empty_title
            } else {
                R.string.runs_outputs_empty_title
            }
        ),
        body = stringResource(
            when {
                tab == RunTab.Outputs -> R.string.runs_outputs_empty_body
                waiting -> R.string.runs_events_empty_waiting
                else -> R.string.runs_events_empty_body
            }
        ),
        modifier = Modifier.testTag(if (tab == RunTab.Events) RunsTags.EVENTS_EMPTY else RunsTags.OUTPUTS_EMPTY)
    )
}

@Composable
internal fun EventRow(event: SessionEvent) {
    val line = describe(event)
    val look = line.look()
    Column(
        modifier = Modifier.testTag(RunsTags.event(event.seq)),
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)
    ) {
        ListRow(
            title = look.title(),
            details = RowDetails(
                supporting = look.supporting,
                secondarySupporting = stringResource(
                    R.string.runs_event_position,
                    formatTime(event.at),
                    event.seq.toString(),
                    event.turn.toString()
                ),
                leadingIcon = look.icon
            )
        )
        look.served?.let {
            ServedText(
                text = it,
                modifier = Modifier.padding(
                    start =
                        AppTheme.spacing.x12 + AppTheme.spacing.x1
                )
            )
        }
    }
}

@Composable
internal fun OutputRow(event: SessionEvent) {
    val line = describe(event)
    AppCard(modifier = Modifier.testTag(RunsTags.output(event.seq))) {
        Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text(
                    text = stringResource(R.string.runs_output_title, event.seq.toString()),
                    style = MaterialTheme.typography.titleMedium,
                    modifier = Modifier.weight(1f)
                )
                Text(
                    text = formatTime(event.at),
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
            val content = (line as? EventLine.ToolResult)?.content ?: line.look().supporting
            if (content.isNullOrEmpty()) {
                Text(
                    text = stringResource(R.string.runs_output_no_content),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            } else {
                ServedText(text = content)
            }
        }
    }
}
