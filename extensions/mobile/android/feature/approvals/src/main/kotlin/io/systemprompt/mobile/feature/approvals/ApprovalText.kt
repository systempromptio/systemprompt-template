package io.systemprompt.mobile.feature.approvals

import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.RunStatus
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import uniffi.systemprompt_mobile.ApprovalOutcome
import uniffi.systemprompt_mobile.ExecutionMode
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.PathAccess
import uniffi.systemprompt_mobile.PolicyWidening
import uniffi.systemprompt_mobile.SessionProvenance
import uniffi.systemprompt_mobile.TransportFailure

/** The message a fault is drawn as. */
@Composable
internal fun faultText(fault: FeatureFault): String = when (fault) {
    FeatureFault.CredentialRefused -> stringResource(R.string.approvals_fault_credential)

    is FeatureFault.Forbidden -> stringResource(R.string.approvals_fault_forbidden)

    FeatureFault.PolicyDenied -> stringResource(R.string.approvals_fault_policy_body)

    is FeatureFault.NotFound -> stringResource(R.string.approvals_fault_not_found)

    is FeatureFault.Limit -> stringResource(R.string.approvals_fault_limit)

    FeatureFault.BelowMinimumVersion -> stringResource(R.string.approvals_fault_below_minimum)

    is FeatureFault.Network -> if (fault.failure is TransportFailure.Certificate) {
        stringResource(R.string.approvals_fault_certificate)
    } else {
        stringResource(R.string.approvals_fault_network)
    }

    is FeatureFault.Protocol -> fault.status?.let {
        stringResource(R.string.approvals_fault_protocol_status, it.toString())
    } ?: stringResource(R.string.approvals_fault_protocol)
}

/** Why the last refresh failed, as the end of the stale line: offline said plainly, anything else as its fault. */
@Composable
internal fun staleCause(fault: FeatureFault): String =
    if (fault.isOffline()) stringResource(R.string.approvals_stale_offline) else faultText(fault)

/** Whether [fault] means the device could not reach the instance (drawn as offline, not as an error). */
internal fun FeatureFault.isOffline(): Boolean =
    this is FeatureFault.Network && failure !is TransportFailure.Certificate

@StringRes
internal fun ExecutionMode.label(): Int = when (this) {
    ExecutionMode.UNRESTRICTED -> R.string.approvals_mode_unrestricted
    ExecutionMode.SANDBOXED -> R.string.approvals_mode_sandboxed
    ExecutionMode.REMOTE -> R.string.approvals_mode_remote
}

@Composable
internal fun SessionProvenance.text(): String = when (this) {
    SessionProvenance.Instance -> stringResource(R.string.approvals_provenance_instance)
    is SessionProvenance.Device -> stringResource(R.string.approvals_provenance_device, deviceId)
}

/** What a widening grants, as one plain phrase. */
@Composable
internal fun PolicyWidening.text(): String = when (this) {
    is PolicyWidening.Path -> stringResource(
        if (access ==
            PathAccess.WRITE
        ) {
            R.string.approvals_widening_path_write
        } else {
            R.string.approvals_widening_path_read
        },
        path
    )

    is PolicyWidening.Destination -> stringResource(
        R.string.approvals_widening_destination,
        v1.host,
        v1.port.toString()
    )
}

/** An outcome as a short label (a list row's chip). */
@StringRes
internal fun ApprovalOutcome.label(): Int = when (this) {
    ApprovalOutcome.Allowed -> R.string.approvals_outcome_allowed
    ApprovalOutcome.AllowedForSession -> R.string.approvals_outcome_allowed_session
    is ApprovalOutcome.Denied -> R.string.approvals_outcome_denied
    ApprovalOutcome.TimedOut -> R.string.approvals_outcome_timed_out
}

/** An outcome this device recorded, as a sentence. */
@StringRes
internal fun ApprovalOutcome.recorded(): Int = when (this) {
    ApprovalOutcome.Allowed -> R.string.approvals_decided_allowed
    ApprovalOutcome.AllowedForSession -> R.string.approvals_decided_allowed_session
    is ApprovalOutcome.Denied -> R.string.approvals_decided_denied
    ApprovalOutcome.TimedOut -> R.string.approvals_decided_timed_out
}

/** The status colour an outcome is drawn in. */
internal fun ApprovalOutcome.status(): RunStatus = when (this) {
    ApprovalOutcome.Allowed, ApprovalOutcome.AllowedForSession -> RunStatus.Succeeded
    is ApprovalOutcome.Denied -> RunStatus.Denied
    ApprovalOutcome.TimedOut -> RunStatus.Failed
}

internal fun formatInstant(instant: Instant): String =
    DateTimeFormatter.ofLocalizedDateTime(FormatStyle.MEDIUM, FormatStyle.SHORT)
        .withZone(ZoneId.systemDefault())
        .format(instant)
