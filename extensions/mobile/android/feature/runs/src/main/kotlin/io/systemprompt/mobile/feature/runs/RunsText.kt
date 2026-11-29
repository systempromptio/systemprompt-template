package io.systemprompt.mobile.feature.runs

import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.RunStatus
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import uniffi.systemprompt_mobile.CertificateRefusal
import uniffi.systemprompt_mobile.ExecutionMode
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile.SchedulePauseReason
import uniffi.systemprompt_mobile.SessionState
import uniffi.systemprompt_mobile.ModeUnavailable
import uniffi.systemprompt_mobile.StreamPhase
import uniffi.systemprompt_mobile.TransportFailure

/** The message a fault of a runs machine is drawn as. */
@Composable
internal fun faultText(fault: FeatureFault): String = when (fault) {
    FeatureFault.CredentialRefused -> stringResource(R.string.runs_fault_credential)

    is FeatureFault.Forbidden -> stringResource(R.string.runs_fault_forbidden)

    is FeatureFault.NotFound -> stringResource(R.string.runs_fault_not_found)

    is FeatureFault.Limit -> stringResource(R.string.runs_fault_limit)

    FeatureFault.BelowMinimumVersion -> stringResource(R.string.runs_fault_below_minimum)

    is FeatureFault.Network -> when (val failure = fault.failure) {
        is TransportFailure.Certificate -> stringResource(certificateText(failure.refusal))
        else -> stringResource(R.string.runs_fault_network)
    }

    is FeatureFault.Protocol -> fault.status?.let { stringResource(R.string.runs_fault_protocol_status, it.toString()) }
        ?: stringResource(R.string.runs_fault_protocol)
}

/** The message the library's refusal to open a run is drawn as. */
@StringRes
internal fun openErrorText(error: MobileException): Int = when (error) {
    is MobileException.NotFound -> R.string.runs_fault_not_found
    is MobileException.Forbidden -> R.string.runs_fault_forbidden
    is MobileException.Network -> R.string.runs_fault_network
    is MobileException.NotSignedIn -> R.string.runs_fault_credential
    else -> R.string.runs_open_failed
}

@StringRes
private fun certificateText(refusal: CertificateRefusal): Int = when (refusal) {
    CertificateRefusal.UNTRUSTED -> R.string.runs_fault_certificate_untrusted
    CertificateRefusal.HOSTNAME_MISMATCH -> R.string.runs_fault_certificate_hostname
    CertificateRefusal.EXPIRED -> R.string.runs_fault_certificate_expired
    CertificateRefusal.OTHER -> R.string.runs_fault_certificate_other
}

/** The colour a run's state is drawn in. */
internal fun SessionState.status(): RunStatus = when (this) {
    SessionState.RUNNING -> RunStatus.Running
    SessionState.AWAITING_APPROVAL, SessionState.IDLE, SessionState.OFFLINE -> RunStatus.Waiting
    SessionState.COMPLETED -> RunStatus.Succeeded
    SessionState.FAILED -> RunStatus.Failed
    SessionState.CANCELLED -> RunStatus.Denied
}

@StringRes
internal fun SessionState.label(): Int = when (this) {
    SessionState.RUNNING -> R.string.runs_state_running
    SessionState.AWAITING_APPROVAL -> R.string.runs_state_awaiting_approval
    SessionState.IDLE -> R.string.runs_state_idle
    SessionState.OFFLINE -> R.string.runs_state_offline
    SessionState.COMPLETED -> R.string.runs_state_completed
    SessionState.FAILED -> R.string.runs_state_failed
    SessionState.CANCELLED -> R.string.runs_state_cancelled
}

@StringRes
internal fun ExecutionMode.label(): Int = when (this) {
    ExecutionMode.UNRESTRICTED -> R.string.runs_mode_unrestricted
    ExecutionMode.SANDBOXED -> R.string.runs_mode_sandboxed
    ExecutionMode.REMOTE -> R.string.runs_mode_remote
}

@StringRes
internal fun SchedulePauseReason.label(): Int = when (this) {
    SchedulePauseReason.BY_OWNER -> R.string.runs_schedule_paused_by_owner
    SchedulePauseReason.REPEATED_FAILURE -> R.string.runs_schedule_paused_repeated_failure
}

/** Why a Remote run cannot be started from this phone, as the sentence under the start screen's notice. */
@StringRes
internal fun ModeUnavailable.explanation(): Int = when (this) {
    ModeUnavailable.NOT_ON_THIS_SURFACE -> R.string.runs_start_unavailable_surface
    ModeUnavailable.NOT_ENABLED_ON_THIS_INSTANCE -> R.string.runs_start_unavailable_not_enabled
    ModeUnavailable.NO_SANDBOX_BACKEND -> R.string.runs_start_unavailable_no_sandbox
    ModeUnavailable.DISABLED_BY_INSTANCE -> R.string.runs_start_unavailable_by_instance
    ModeUnavailable.DISABLED_BY_ADMINISTRATOR -> R.string.runs_start_unavailable_by_administrator
}

/** How a followed stream is shown: its colour and its words. */
internal data class StreamLook(val status: RunStatus, @param:StringRes val label: Int)

internal fun StreamPhase.look(): StreamLook = when (this) {
    StreamPhase.Idle -> StreamLook(RunStatus.Waiting, R.string.runs_stream_idle)

    StreamPhase.Connecting -> StreamLook(RunStatus.Waiting, R.string.runs_stream_connecting)

    is StreamPhase.Reconnecting -> StreamLook(RunStatus.Waiting, R.string.runs_stream_reconnecting)

    StreamPhase.Live -> StreamLook(RunStatus.Running, R.string.runs_stream_live)

    StreamPhase.Paused -> StreamLook(RunStatus.Waiting, R.string.runs_stream_paused)

    StreamPhase.Finished -> StreamLook(RunStatus.Succeeded, R.string.runs_stream_finished)

    is StreamPhase.Failed -> StreamLook(RunStatus.Failed, R.string.runs_stream_failed)
}

/** A list or card time, to the minute; only a run's event rows carry seconds ([formatTime]). */
internal fun formatInstant(instant: Instant): String = DateTimeFormatter
    .ofLocalizedDateTime(FormatStyle.MEDIUM, FormatStyle.SHORT)
    .withZone(ZoneId.systemDefault())
    .format(instant)

internal fun formatTime(instant: Instant): String =
    DateTimeFormatter.ofLocalizedTime(FormatStyle.MEDIUM).withZone(ZoneId.systemDefault()).format(instant)
