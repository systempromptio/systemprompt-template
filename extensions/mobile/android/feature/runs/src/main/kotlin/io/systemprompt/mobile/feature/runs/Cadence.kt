package io.systemprompt.mobile.feature.runs

import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import java.time.DayOfWeek
import java.time.LocalTime
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import java.time.format.TextStyle

/** The plain shape of a five-field cron cadence, when it has one; drawing only, the instance owns the schedule. */
internal sealed interface Cadence {
    /** Every day at [at]. */
    data class Daily(val at: LocalTime) : Cadence

    /** Monday to Friday at [at]. */
    data class Weekdays(val at: LocalTime) : Cadence

    /** Once a week, on [day] at [at]. */
    data class Weekly(val day: DayOfWeek, val at: LocalTime) : Cadence

    /** Every hour, at [minute] past. */
    data class Hourly(val minute: Int) : Cadence

    /** Every [minutes] minutes. */
    data class EveryMinutes(val minutes: Int) : Cadence
}

private const val FIELDS = 5
private const val LAST_MINUTE = 59
private const val LAST_HOUR = 23
private const val SUNDAY_AFTER = 7
private const val MINUTE = 0
private const val HOUR = 1
private const val DAY_OF_MONTH = 2
private const val MONTH = 3
private const val DAY_OF_WEEK = 4

/** [cron]'s plain shape, or null when it has none of the common ones. */
internal fun cadenceOf(cron: String): Cadence? {
    val fields = cron.trim().split(Regex("\\s+"))
    val dated = fields.size == FIELDS && fields[DAY_OF_MONTH] == "*" && fields[MONTH] == "*"
    return if (dated) shapeOf(fields[MINUTE], fields[HOUR], fields[DAY_OF_WEEK]) else null
}

private fun shapeOf(minute: String, hour: String, dayOfWeek: String): Cadence? {
    val everyMinutes = if (minute.startsWith("*/")) number(minute.removePrefix("*/"), LAST_MINUTE) else null
    return when {
        everyMinutes != null -> everyMinutes.takeIf { it > 0 && hour == "*" && dayOfWeek == "*" }
            ?.let { Cadence.EveryMinutes(it) }

        minute.startsWith("*/") -> null

        hour == "*" -> number(minute, LAST_MINUTE)?.takeIf { dayOfWeek == "*" }?.let { Cadence.Hourly(it) }

        else -> atTime(minute, hour)?.let { timed(it, dayOfWeek) }
    }
}

private fun atTime(minute: String, hour: String): LocalTime? {
    val m = number(minute, LAST_MINUTE)
    val h = number(hour, LAST_HOUR)
    return if (m != null && h != null) LocalTime.of(h, m) else null
}

private fun timed(at: LocalTime, dayOfWeek: String): Cadence? = when (dayOfWeek) {
    "*" -> Cadence.Daily(at)

    "1-5" -> Cadence.Weekdays(at)

    else -> number(dayOfWeek, SUNDAY_AFTER)?.let {
        Cadence.Weekly(if (it == 0) DayOfWeek.SUNDAY else DayOfWeek.of(it), at)
    }
}

private fun number(field: String, max: Int): Int? =
    field.takeIf { it.all(Char::isDigit) }?.toIntOrNull()?.takeIf { it in 0..max }

/** [cron] in words for the common shapes, or null when it has no plain form. */
@Composable
internal fun cadenceText(cron: String): String? {
    val locale = LocalConfiguration.current.locales[0]
    val time = { at: LocalTime -> DateTimeFormatter.ofLocalizedTime(FormatStyle.SHORT).withLocale(locale).format(at) }
    return when (val cadence = cadenceOf(cron)) {
        is Cadence.Daily -> stringResource(R.string.runs_cadence_daily, time(cadence.at))

        is Cadence.Weekdays -> stringResource(R.string.runs_cadence_weekdays, time(cadence.at))

        is Cadence.Weekly -> stringResource(
            R.string.runs_cadence_weekly,
            cadence.day.getDisplayName(TextStyle.FULL, locale),
            time(cadence.at)
        )

        is Cadence.Hourly -> if (cadence.minute == 0) {
            stringResource(R.string.runs_cadence_hourly)
        } else {
            pluralStringResource(R.plurals.runs_cadence_hourly_at, cadence.minute, cadence.minute)
        }

        is Cadence.EveryMinutes ->
            pluralStringResource(R.plurals.runs_cadence_every_minutes, cadence.minutes, cadence.minutes)

        null -> null
    }
}
