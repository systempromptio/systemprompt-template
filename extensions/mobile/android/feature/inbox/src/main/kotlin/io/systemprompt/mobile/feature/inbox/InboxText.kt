package io.systemprompt.mobile.feature.inbox

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import java.util.Locale
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.PushProvider
import uniffi.systemprompt_mobile.TransportFailure

/** The sentence a fault is drawn as: what went wrong, in the person's terms. */
@Composable
internal fun faultText(fault: FeatureFault): String = when (fault) {
    FeatureFault.CredentialRefused -> stringResource(R.string.inbox_fault_credential)

    is FeatureFault.Forbidden -> stringResource(R.string.inbox_fault_forbidden)

    FeatureFault.PolicyDenied -> stringResource(R.string.inbox_fault_policy)

    is FeatureFault.NotFound -> stringResource(R.string.inbox_fault_not_found)

    is FeatureFault.Limit -> stringResource(R.string.inbox_fault_limit)

    FeatureFault.BelowMinimumVersion -> stringResource(R.string.inbox_fault_below_minimum)

    is FeatureFault.Network -> if (fault.failure is TransportFailure.Certificate) {
        stringResource(R.string.inbox_fault_certificate)
    } else {
        stringResource(R.string.inbox_fault_network)
    }

    is FeatureFault.Protocol -> fault.status?.let {
        stringResource(R.string.inbox_fault_protocol_status, it.toString())
    } ?: stringResource(R.string.inbox_fault_protocol)
}

/** Why the last refresh failed, as the end of the stale line: offline said plainly, anything else as its fault. */
@Composable
internal fun staleCause(fault: FeatureFault): String =
    if (fault.isOffline()) stringResource(R.string.inbox_stale_offline) else faultText(fault)

/** Whether [fault] means the device could not reach the instance (drawn as offline, not as an error). */
fun FeatureFault.isOffline(): Boolean = this is FeatureFault.Network && failure !is TransportFailure.Certificate

/** Who a notification is from, as one phrase. */
@Composable
internal fun Sender.text(): String = when (this) {
    is Sender.Person -> stringResource(R.string.inbox_from_person, id)
    is Sender.Agent -> stringResource(R.string.inbox_from_agent, name)
    is Sender.Through -> stringResource(R.string.inbox_from_through, person, agent)
}

/** The unread count as the feed's heading: exact, or a floor when the instance capped it. */
@Composable
internal fun unreadText(unread: Long, capped: Boolean): String {
    val count = unread.coerceIn(0, Int.MAX_VALUE.toLong()).toInt()
    return if (capped) {
        pluralStringResource(R.plurals.inbox_unread_capped, count, count)
    } else {
        pluralStringResource(R.plurals.inbox_unread, count, count)
    }
}

@Composable
internal fun PushProvider.text(): String = when (this) {
    PushProvider.FCM -> stringResource(R.string.inbox_push_provider_fcm)
    PushProvider.APNS -> stringResource(R.string.inbox_push_provider_apns)
}

/** An instant to the minute, in the device's zone and language: a date and a time, never seconds. */
fun formatMinute(instant: Instant, zone: ZoneId = ZoneId.systemDefault(), locale: Locale = Locale.getDefault()): String =
    DateTimeFormatter.ofLocalizedDateTime(FormatStyle.MEDIUM, FormatStyle.SHORT)
        .withLocale(locale)
        .withZone(zone)
        .format(instant)
