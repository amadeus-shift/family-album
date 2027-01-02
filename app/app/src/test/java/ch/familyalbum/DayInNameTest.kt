package ch.familyalbum

import java.time.LocalDate
import org.junit.Assert.assertEquals
import org.junit.Test

class DayInNameTest {
    @Test
    fun namesOfMessengersAndCameras() {
        val day = LocalDate.of(2026, 8, 4)
        for (name in listOf("IMG-20260804-WA0003.jpg", "signal-2026-08-04-12-30-11-123.jpg", "PXL_20260804_101112123.jpg", "Screenshot_2026.08.04.png", "20260804.jpg")) {
            assertEquals(name, day, dayInName(name))
        }
    }

    @Test
    fun otherNumbersAreNoDay() {
        for (name in listOf("1000000123.jpg", "IMG_2026.jpg", "20261341.jpg", "120260804.jpg", "2026-0804.jpg", "20990101.jpg", "Ferien.jpg")) {
            assertEquals(name, null, dayInName(name))
        }
    }
}
