package io.systemprompt.mobile.feature.runs

import java.time.DayOfWeek
import java.time.LocalTime
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class CadenceTest {
    @Test
    fun theCommonShapesHaveAPlainForm() {
        assertEquals(Cadence.Daily(LocalTime.of(6, 30)), cadenceOf("30 6 * * *"))
        assertEquals(Cadence.Weekdays(LocalTime.of(9, 0)), cadenceOf("0 9 * * 1-5"))
        assertEquals(Cadence.Weekly(DayOfWeek.MONDAY, LocalTime.of(9, 0)), cadenceOf("0 9 * * 1"))
        assertEquals(Cadence.Weekly(DayOfWeek.SUNDAY, LocalTime.of(18, 15)), cadenceOf("15 18 * * 0"))
        assertEquals(Cadence.Weekly(DayOfWeek.SUNDAY, LocalTime.of(18, 15)), cadenceOf("15 18 * * 7"))
        assertEquals(Cadence.Hourly(0), cadenceOf("0 * * * *"))
        assertEquals(Cadence.Hourly(45), cadenceOf(" 45  * * * * "))
        assertEquals(Cadence.EveryMinutes(15), cadenceOf("*/15 * * * *"))
    }

    @Test
    fun anythingElseIsDrawnAsItsCron() {
        listOf(
            "0 7 1 * *",
            "0 7 * 6 *",
            "0 7 * * 1,3",
            "0 7,19 * * *",
            "*/0 * * * *",
            "*/15 9 * * *",
            "60 7 * * *",
            "0 24 * * *",
            "0 7 * * 8",
            "0 7 * *",
            "@daily",
            ""
        ).forEach { assertNull(it, cadenceOf(it)) }
    }
}
