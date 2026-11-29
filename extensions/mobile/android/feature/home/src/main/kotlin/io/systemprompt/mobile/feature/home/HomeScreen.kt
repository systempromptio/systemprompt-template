package io.systemprompt.mobile.feature.home

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppIconButton
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.AppTopBar
import io.systemprompt.mobile.design.Banner
import io.systemprompt.mobile.design.BannerTone
import io.systemprompt.mobile.design.EmptyState
import io.systemprompt.mobile.design.ErrorState
import io.systemprompt.mobile.design.IconAction
import io.systemprompt.mobile.design.ListRow
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.design.RowDetails
import io.systemprompt.mobile.design.SectionHeader
import io.systemprompt.mobile.design.StatusChip
import io.systemprompt.mobile.design.UiAction
import io.systemprompt.mobile.feature.api.Routes
import uniffi.systemprompt_mobile.CertificateRefusal
import uniffi.systemprompt_mobile.Feature
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.HomeSnapshot
import uniffi.systemprompt_mobile.TransportFailure
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle

/** The ids the tests and the screenshot tour look for. */
object HomeTags {
    const val SCREEN = "shell.home"
    const val LOADING = "shell.home.loading"
    const val EMPTY = "shell.home.empty"
    const val ERROR = "shell.home.error"
    const val STALE = "shell.home.stale"
    const val DISABLED = "shell.home.disabled"
    const val SIGN_OUT = "shell.home.sign_out"
    const val FEATURE_DISABLED = "shell.feature_disabled"

    fun row(key: String): String = "shell.home.row.$key"
}

/** What home's top bar shows: the instance and who is signed in, and the actions the shell puts there. */
data class HomeHeader(val title: String, val subtitle: String?, val actions: List<IconAction>)

/**
 * shell.home: what needs the person (pending approvals), what is running, the agents and the unread count,
 * each part only when its feature is in this build and admitted; the features the instance turned off; and
 * every phase of the library's home (loading, empty, stale with its time, error with a retry).
 */
@Composable
fun HomeScreen(
    state: HomeSnapshot,
    header: HomeHeader,
    onOpen: (String) -> Unit,
    onRefresh: () -> Unit,
    onSignOut: () -> Unit,
    modifier: Modifier = Modifier
) {
    Column(modifier = modifier.fillMaxSize().testTag(HomeTags.SCREEN)) {
        AppTopBar(title = header.title, subtitle = header.subtitle) {
            header.actions.forEach { AppIconButton(icon = it.icon, contentDescription = it.label, onClick = it.onClick) }
            AppIconButton(
                icon = AppIcons.SignOut,
                contentDescription = stringResource(R.string.home_sign_out),
                onClick = onSignOut,
                modifier = Modifier.testTag(HomeTags.SIGN_OUT)
            )
        }
        Column(
            modifier = Modifier
                .verticalScroll(rememberScrollState())
                .widthIn(max = AppTheme.spacing.contentMaxWidth)
                .fillMaxWidth()
                .align(Alignment.CenterHorizontally)
                .padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x3),
            verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)
        ) {
            HomeBody(state, onOpen, onRefresh)
            DisabledFeatures(state.disabled, onOpen)
        }
    }
}

@Composable
private fun HomeBody(state: HomeSnapshot, onOpen: (String) -> Unit, onRefresh: () -> Unit) {
    when (val phase = state.phase) {
        FeaturePhase.Loading -> LoadingSkeleton(rows = SKELETON_ROWS, modifier = Modifier.testTag(HomeTags.LOADING))

        FeaturePhase.Empty -> EmptyState(
            icon = AppIcons.Home,
            title = stringResource(R.string.home_empty_title),
            body = stringResource(R.string.home_empty_body),
            action = UiAction(stringResource(R.string.home_refresh), onRefresh),
            modifier = Modifier.testTag(HomeTags.EMPTY)
        )

        is FeaturePhase.Error -> ErrorState(
            title = stringResource(R.string.home_error_title),
            body = faultText(phase.fault),
            retry = UiAction(stringResource(R.string.home_refresh), onRefresh),
            modifier = Modifier.testTag(HomeTags.ERROR)
        )

        FeaturePhase.Content, FeaturePhase.Waiting, is FeaturePhase.Stale -> {
            if (phase is FeaturePhase.Stale) {
                Banner(
                    tone = BannerTone.SyncError,
                    message = stringResource(R.string.home_stale, formatInstant(phase.since)),
                    action = UiAction(stringResource(R.string.home_refresh), onRefresh),
                    modifier = Modifier.testTag(HomeTags.STALE)
                )
            }
            if (phase == FeaturePhase.Waiting) LoadingSkeleton(rows = 1)
            homeSections(state).forEach { HomeSectionCard(it, onOpen) }
        }
    }
}

@Composable
private fun HomeSectionCard(section: HomeSection, onOpen: (String) -> Unit) {
    Column(modifier = Modifier.testTag(section.kind.tag)) {
        SectionHeader(title = stringResource(section.kind.title))
        AppCard(contentPadding = PaddingValues(vertical = AppTheme.spacing.x1)) {
            section.rows.forEachIndexed { index, row ->
                if (index > 0) HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
                HomeRowItem(row, section.kind, onOpen)
            }
        }
    }
}

@Composable
private fun HomeRowItem(row: HomeRow, kind: HomeSectionKind, onOpen: (String) -> Unit) {
    val status = row.status
    val label = row.statusLabel
    ListRow(
        title = row.title.text(),
        details = RowDetails(
            supporting = row.supporting?.text(),
            leadingIcon = kind.icon,
            chevron = row.route != null
        ),
        onClick = row.route?.let { route -> { onOpen(route) } },
        modifier = Modifier
            .padding(horizontal = AppTheme.spacing.x4)
            .testTag(HomeTags.row(row.key))
    )
    if (status != null && label != null) {
        StatusChip(
            status = status,
            label = stringResource(label),
            modifier = Modifier.padding(start = AppTheme.spacing.x16 + AppTheme.spacing.x4, bottom = AppTheme.spacing.x3)
        )
    }
}

@Composable
private fun DisabledFeatures(disabled: List<Feature>, onOpen: (String) -> Unit) {
    if (disabled.isEmpty()) return
    Column(modifier = Modifier.testTag(HomeTags.DISABLED)) {
        SectionHeader(title = stringResource(R.string.home_section_disabled))
        AppCard(contentPadding = PaddingValues(vertical = AppTheme.spacing.x1)) {
            disabled.forEachIndexed { index, feature ->
                if (index > 0) HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
                ListRow(
                    title = stringResource(feature.title()),
                    details = RowDetails(
                        supporting = stringResource(R.string.home_disabled_supporting),
                        leadingIcon = AppIcons.Lock,
                        chevron = true,
                        muted = true
                    ),
                    onClick = { onOpen(Routes.disabled(feature.routeName())) },
                    modifier = Modifier
                        .padding(horizontal = AppTheme.spacing.x4)
                        .testTag(HomeTags.row("disabled.${feature.routeName()}"))
                )
            }
        }
    }
}

/** The message a fault of home's phase is drawn as. */
@Composable
internal fun faultText(fault: FeatureFault): String = when (fault) {
    FeatureFault.CredentialRefused -> stringResource(R.string.home_fault_credential)
    is FeatureFault.Forbidden -> stringResource(R.string.home_fault_forbidden)
    is FeatureFault.NotFound -> stringResource(R.string.home_fault_not_found)
    is FeatureFault.Limit -> stringResource(R.string.home_fault_limit)
    FeatureFault.BelowMinimumVersion -> stringResource(R.string.home_fault_below_minimum)
    is FeatureFault.Network -> when (val failure = fault.failure) {
        is TransportFailure.Certificate -> stringResource(certificateText(failure.refusal))
        else -> stringResource(R.string.home_fault_network)
    }
    is FeatureFault.Protocol -> fault.status?.let { stringResource(R.string.home_fault_protocol_status, it.toString()) }
        ?: stringResource(R.string.home_fault_protocol)
}

@StringRes
private fun certificateText(refusal: CertificateRefusal): Int = when (refusal) {
    CertificateRefusal.UNTRUSTED -> R.string.home_fault_certificate_untrusted
    CertificateRefusal.HOSTNAME_MISMATCH -> R.string.home_fault_certificate_hostname
    CertificateRefusal.EXPIRED -> R.string.home_fault_certificate_expired
    CertificateRefusal.OTHER -> R.string.home_fault_certificate_other
}

/** The name a feature is shown by. */
@StringRes
fun Feature.title(): Int = when (this) {
    Feature.CHAT -> R.string.home_feature_chat
    Feature.RUNS -> R.string.home_feature_runs
    Feature.APPROVALS -> R.string.home_feature_approvals
    Feature.INBOX -> R.string.home_feature_inbox
    Feature.DOCUMENTS -> R.string.home_feature_documents
    Feature.PREFERENCES -> R.string.home_feature_preferences
}

/** The feature's name in a route ([Routes.disabled]). */
fun Feature.routeName(): String = name.lowercase()

/** The feature a [Routes.DISABLED] route names, if any. */
fun featureOfRoute(name: String?): Feature? = Feature.entries.firstOrNull { it.routeName() == name }

internal fun formatInstant(instant: Instant): String =
    DateTimeFormatter.ofLocalizedDateTime(FormatStyle.MEDIUM).withZone(ZoneId.systemDefault()).format(instant)

private const val SKELETON_ROWS = 4
