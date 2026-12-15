package dev.moicr.bodoque

import dev.moicr.bodoque.ui.components.dock.DockMotion
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.math.abs

class DockMotionTest {
    @Test
    fun entranceStartsAsBallAndSettlesToFullDock() {
        val t0 = DockMotion.sampleEntrance(0f, DockMotion.ENTRANCE_SLOT_COUNT)
        assertFalse(t0.finished)
        assertTrue(abs(t0.widthDp - t0.heightDp) < 1e-4f)
        assertTrue(abs(t0.radiusDp - t0.heightDp * 0.5f) < 1e-4f)
        assertTrue(t0.heightDp < DockMotion.DOCK_HEIGHT_DP)
        assertTrue(t0.dockOffsetYDp > 0f)
        assertEquals(DockMotion.ENTRANCE_SLOT_COUNT, t0.items.size)
        assertTrue(t0.items.all { it.opacity == 0f })

        val t120 = DockMotion.sampleEntrance(120f, DockMotion.ENTRANCE_SLOT_COUNT)
        assertFalse(t120.finished)
        assertTrue(abs(t120.widthDp - t120.heightDp) < 1e-4f)
        assertTrue(t120.dotOpacity > 0.9f)

        val t400 = DockMotion.sampleEntrance(400f, DockMotion.ENTRANCE_SLOT_COUNT)
        assertFalse(t400.finished)
        assertTrue(t400.widthDp > DockMotion.DOCK_BALL_SIZE_DP)
        assertTrue(t400.widthDp <= DockMotion.DOCK_EXPANDED_WIDTH_DP + 12f)
        assertTrue(t400.radiusDp < DockMotion.DOCK_BALL_RADIUS_DP)
        assertTrue(t400.radiusDp >= DockMotion.DOCK_EXPANDED_RADIUS_DP)
        assertTrue(t400.items.first().opacity > t400.items.last().opacity)

        val end = DockMotion.sampleEntrance(DockMotion.TOTAL_ENTER_MS, DockMotion.ENTRANCE_SLOT_COUNT)
        assertTrue(end.finished)
        assertEquals(DockMotion.DOCK_EXPANDED_WIDTH_DP, end.widthDp)
        assertEquals(DockMotion.DOCK_HEIGHT_DP, end.heightDp)
        assertEquals(DockMotion.DOCK_EXPANDED_RADIUS_DP, end.radiusDp)
        assertEquals(0f, end.dockOffsetYDp)
        assertEquals(1f, end.dockOpacity)
        assertEquals(0f, end.dotOpacity)
        assertEquals(1f, end.indicatorOpacity)
        assertTrue(end.items.all { it.opacity == 1f && it.offsetYDp == 0f })
    }

    @Test
    fun indicatorRectStretchesInMotionAndIsExactAtRest() {
        val rest = DockMotion.indicatorRect(48f, 48f)
        assertEquals(48f, rest.leftDp)
        assertEquals(0f, rest.topDp)
        assertEquals(DockMotion.ITEM_SIZE_DP, rest.widthDp)
        assertEquals(DockMotion.ITEM_SIZE_DP, rest.heightDp)

        val moving = DockMotion.indicatorRect(10f, 96f)
        assertTrue(moving.widthDp > DockMotion.ITEM_SIZE_DP)
        assertTrue(moving.heightDp < DockMotion.ITEM_SIZE_DP)
        assertTrue(moving.leftDp < 10f)
        assertTrue(moving.topDp > 0f)
    }

    @Test
    fun customerDockWidthIsCompactAndPositive() {
        assertTrue(DockMotion.CUSTOMER_DOCK_WIDTH_DP > DockMotion.DOCK_BALL_SIZE_DP)
        assertTrue(DockMotion.CUSTOMER_DOCK_WIDTH_DP < DockMotion.DOCK_EXPANDED_WIDTH_DP)
    }
}
