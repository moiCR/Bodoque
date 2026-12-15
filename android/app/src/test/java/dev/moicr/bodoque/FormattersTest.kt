package dev.moicr.bodoque

import dev.moicr.bodoque.ui.components.addDaysIso
import dev.moicr.bodoque.ui.components.customerInitials
import dev.moicr.bodoque.ui.components.formatColones
import dev.moicr.bodoque.ui.components.isPositiveAmount
import dev.moicr.bodoque.ui.components.parsePositiveMoney
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class FormattersTest {
    @Test
    fun formatsColonesAndChecksPositivity() {
        assertEquals("₡1,500", formatColones("1500"))
        assertEquals("₡1,500", formatColones("1500.00"))
        assertEquals("₡12,350.50", formatColones("12350.5"))
        assertEquals("₡0", formatColones(""))

        assertTrue(isPositiveAmount("100"))
        assertFalse(isPositiveAmount("0"))
        assertFalse(isPositiveAmount("0.00"))
    }

    @Test
    fun parsesMoneyAndInitialsAndDatesCleanly() {
        assertEquals("2500.50", parsePositiveMoney("₡2,500.5", "Monto").getOrNull())
        assertTrue(parsePositiveMoney("-5", "Monto").isFailure)
        assertTrue(parsePositiveMoney("0", "Monto", allowZero = false).isFailure)

        assertEquals("MM", customerInitials("Moisés Marenco"))
        assertEquals("MV", customerInitials("Moisés Marenco Vives"))
        assertEquals("BO", customerInitials("Bodoque"))
        assertEquals("CL", customerInitials("  "))

        assertEquals("2026-12-21", addDaysIso("2026-12-14", 7))
        assertEquals("2027-01-04", addDaysIso("2026-12-28", 7))
    }
}
