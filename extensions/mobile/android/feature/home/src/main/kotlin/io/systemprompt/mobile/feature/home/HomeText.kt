package io.systemprompt.mobile.feature.home

import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import uniffi.systemprompt_mobile.CertificateRefusal
import uniffi.systemprompt_mobile.Feature
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.TransportFailure

/** The message a fault of home's phase is drawn as. */
@Composable
internal fun faultText(fault: FeatureFault): String = when (fault) {
    FeatureFault.CredentialRefused -> stringResource(R.string.home_fault_credential)

    is FeatureFault.Forbidden -> stringResource(R.string.home_fault_forbidden)

    FeatureFault.PolicyDenied -> stringResource(R.string.home_fault_policy_denied)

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
