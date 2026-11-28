package io.systemprompt.mobile.feature.signin

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.R
import io.systemprompt.mobile.design.AgentAvatar
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.ListRow
import io.systemprompt.mobile.design.RowDetails
import io.systemprompt.mobile.design.SectionHeader
import uniffi.systemprompt_mobile.AppRelease

/** What a discovered instance says about itself, and where it offers each platform's app, as one card. */
@Composable
internal fun FoundInstance(found: DiscoveryState.Found) {
    val name = found.instance.displayName ?: stringResource(R.string.sign_in_instance_unnamed)
    AppCard(
        contentPadding = PaddingValues(
            start = AppTheme.spacing.x4,
            end = AppTheme.spacing.x4,
            top = AppTheme.spacing.x4,
            bottom = AppTheme.spacing.x1
        )
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3),
            verticalAlignment = Alignment.CenterVertically
        ) {
            AgentAvatar(name = name, size = AppTheme.sizes.avatarLarge)
            Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)) {
                Text(
                    text = name,
                    style = MaterialTheme.typography.titleLarge,
                    modifier = Modifier.testTag(InstanceScreenTags.DISPLAY_NAME)
                )
                Text(
                    text = found.instance.address,
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
        }
        found.instance.signInHint?.let { hint ->
            Text(
                text = hint,
                style = MaterialTheme.typography.bodyMedium,
                modifier = Modifier.padding(top = AppTheme.spacing.x4)
            )
        }
        HorizontalDivider(
            color = MaterialTheme.colorScheme.outlineVariant,
            modifier = Modifier.padding(top = AppTheme.spacing.x4, bottom = AppTheme.spacing.x2)
        )
        SectionHeader(title = stringResource(R.string.sign_in_instance_apps_header))
        OfferedApp(
            release = found.android,
            title = R.string.sign_in_instance_android_app_title,
            notOffered = R.string.sign_in_instance_android_app_none
        )
        HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
        OfferedApp(
            release = found.ios,
            title = R.string.sign_in_instance_ios_app_title,
            notOffered = R.string.sign_in_instance_ios_app_none
        )
    }
}

@Composable
private fun OfferedApp(release: AppRelease?, @StringRes title: Int, @StringRes notOffered: Int) {
    ListRow(
        title = stringResource(title),
        details = RowDetails(
            supporting = release?.location ?: stringResource(notOffered),
            secondarySupporting = release?.minVersion?.let {
                stringResource(R.string.sign_in_instance_app_min_version, it)
            },
            leadingIcon = AppIcons.Phone,
            muted = release == null
        )
    )
}
