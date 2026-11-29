package io.systemprompt.mobile.feature.documents

import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalLocale
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import java.time.Instant
import java.time.OffsetDateTime
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.DateTimeParseException
import java.time.format.FormatStyle
import java.util.Locale
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.Limit
import uniffi.systemprompt_mobile.TransportFailure

/** The message a fault is drawn as: what happened, in one sentence. */
@Composable
internal fun faultText(fault: FeatureFault): String = when (fault) {
    FeatureFault.CredentialRefused -> stringResource(R.string.documents_fault_credential)

    is FeatureFault.Forbidden -> stringResource(R.string.documents_fault_forbidden)

    FeatureFault.PolicyDenied -> stringResource(R.string.documents_fault_policy)

    is FeatureFault.NotFound -> stringResource(R.string.documents_fault_not_found)

    is FeatureFault.Limit -> (fault.limit as? Limit.Instance)?.let {
        stringResource(R.string.documents_fault_limit_status, it.status.toString())
    } ?: stringResource(R.string.documents_fault_limit)

    FeatureFault.BelowMinimumVersion -> stringResource(R.string.documents_fault_below_minimum)

    is FeatureFault.Network -> if (fault.failure is TransportFailure.Certificate) {
        stringResource(R.string.documents_fault_certificate)
    } else {
        stringResource(R.string.documents_fault_network)
    }

    is FeatureFault.Protocol -> fault.status?.let {
        stringResource(R.string.documents_fault_protocol_status, it.toString())
    } ?: stringResource(R.string.documents_fault_protocol)
}

/** Why the last refresh failed, as the end of the stale line: offline said plainly, anything else as its fault. */
@Composable
internal fun staleCause(fault: FeatureFault): String =
    if (fault.isOffline()) stringResource(R.string.documents_stale_offline) else faultText(fault)

/** Whether [this] means the device could not reach the instance (drawn as offline, not as an error). */
internal fun FeatureFault.isOffline(): Boolean =
    this is FeatureFault.Network && failure !is TransportFailure.Certificate

/** An instant to the minute, in the device's zone and locale. */
internal fun formatInstant(
    instant: Instant,
    zone: ZoneId = ZoneId.systemDefault(),
    locale: Locale = Locale.getDefault()
): String = DateTimeFormatter.ofLocalizedDateTime(FormatStyle.MEDIUM, FormatStyle.SHORT)
    .withLocale(locale)
    .withZone(zone)
    .format(instant)

/** An instant the Drive serves as RFC 3339 text, or null when the text is not one. */
internal fun servedInstant(text: String): Instant? = try {
    OffsetDateTime.parse(text).toInstant()
} catch (_: DateTimeParseException) {
    null
}

/** A served instant to the minute; text that is not an instant is shown as the instance served it. */
@Composable
internal fun servedTime(text: String): String = servedInstant(text)?.let { formatInstant(it) } ?: text

/** The unit a size is drawn in, with the resource that draws an amount of it. */
internal enum class SizeUnit(@StringRes val label: Int?) {
    Bytes(null),
    Kilobytes(R.string.documents_size_kilobytes),
    Megabytes(R.string.documents_size_megabytes),
    Gigabytes(R.string.documents_size_gigabytes)
}

/** A size as an amount of one unit (1024 of one make the next). */
internal data class SizeAmount(val unit: SizeUnit, val amount: Double)

internal fun sizeAmount(bytes: ULong): SizeAmount {
    val value = bytes.toDouble()
    return when {
        bytes < KIB -> SizeAmount(SizeUnit.Bytes, value)
        bytes < MIB -> SizeAmount(SizeUnit.Kilobytes, value / KIB.toDouble())
        bytes < GIB -> SizeAmount(SizeUnit.Megabytes, value / MIB.toDouble())
        else -> SizeAmount(SizeUnit.Gigabytes, value / GIB.toDouble())
    }
}

/** A size in bytes as words: a count of bytes below a kilobyte, else one decimal of the largest unit. */
@Composable
internal fun sizeText(bytes: ULong): String {
    val size = sizeAmount(bytes)
    return if (size.unit == SizeUnit.Bytes) {
        pluralStringResource(R.plurals.documents_size_bytes, bytes.toInt(), bytes.toLong())
    } else {
        stringResource(
            checkNotNull(size.unit.label),
            String.format(LocalLocale.current.platformLocale, "%.1f", size.amount)
        )
    }
}

private const val KIB: ULong = 1024u
private const val MIB: ULong = 1_048_576u
private const val GIB: ULong = 1_073_741_824u
