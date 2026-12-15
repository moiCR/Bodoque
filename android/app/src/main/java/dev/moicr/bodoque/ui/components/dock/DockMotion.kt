package dev.moicr.bodoque.ui.components.dock

import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.min
import kotlin.math.sin
import kotlin.math.sqrt

data class DockItemAnim(
    val opacity: Float,
    val offsetYDp: Float,
)

data class DockEntranceFrame(
    val widthDp: Float,
    val heightDp: Float,
    val radiusDp: Float,
    val dockOffsetYDp: Float,
    val dockOpacity: Float,
    val dotOpacity: Float,
    val indicatorOpacity: Float,
    val items: List<DockItemAnim>,
    val finished: Boolean,
)

data class IndicatorRect(
    val leftDp: Float,
    val topDp: Float,
    val widthDp: Float,
    val heightDp: Float,
)

object DockMotion {
    const val DOCK_HEIGHT_DP = 56f
    const val DOCK_BALL_SIZE_DP = 56f
    const val DOCK_PADDING_DP = 6f
    const val DOCK_BALL_RADIUS_DP = 28f
    const val DOCK_EXPANDED_RADIUS_DP = 20f
    const val ITEM_SIZE_DP = 44f
    const val ITEM_RADIUS_DP = 14f
    const val ITEM_GAP_DP = 4f
    const val ITEM_STRIDE_DP = ITEM_SIZE_DP + ITEM_GAP_DP
    const val ICON_SIZE_DP = 19f
    const val DIVIDER_BLOCK_WIDTH_DP = 15f

    const val NAV_COUNT = 4
    const val UTILITY_COUNT = 1
    const val CUSTOMER_NAV_COUNT = 3
    const val ENTRANCE_SLOT_COUNT = NAV_COUNT + 1 + UTILITY_COUNT

    const val NAV_CONTAINER_WIDTH_DP =
        NAV_COUNT * ITEM_SIZE_DP + (NAV_COUNT - 1) * ITEM_GAP_DP
    const val CUSTOMER_NAV_CONTAINER_WIDTH_DP =
        CUSTOMER_NAV_COUNT * ITEM_SIZE_DP + (CUSTOMER_NAV_COUNT - 1) * ITEM_GAP_DP
    const val UTILITY_CONTAINER_WIDTH_DP =
        UTILITY_COUNT * ITEM_SIZE_DP + (UTILITY_COUNT - 1) * ITEM_GAP_DP
    const val DOCK_EXPANDED_WIDTH_DP =
        DOCK_PADDING_DP * 2f + NAV_CONTAINER_WIDTH_DP + DIVIDER_BLOCK_WIDTH_DP + UTILITY_CONTAINER_WIDTH_DP
    const val CUSTOMER_DOCK_WIDTH_DP =
        DOCK_PADDING_DP * 2f + UTILITY_CONTAINER_WIDTH_DP + DIVIDER_BLOCK_WIDTH_DP + CUSTOMER_NAV_CONTAINER_WIDTH_DP

    const val TOTAL_ENTER_MS = 820f
    private const val BALL_POP_MS = 180f
    private const val BALL_RISE_MS = 220f
    private const val EXPAND_START_MS = 140f
    private const val STAGGER_START_MS = 220f
    private const val STAGGER_STEP_MS = 52f
    private const val ITEM_FADE_MS = 240f

    private fun easeOutCubic(t: Float): Float {
        val c = t.coerceIn(0f, 1f)
        val inv = 1f - c
        return 1f - inv * inv * inv
    }

    private fun easeOutBack(t: Float): Float {
        val c = t.coerceIn(0f, 1f)
        val c1 = 1.25f
        val c3 = c1 + 1f
        val u = c - 1f
        return 1f + c3 * (u * u * u) + c1 * (u * u)
    }

    /** Exact analytical underdamped spring matching SpringConfig(stiffness=280, damping=26, mass=1). */
    private fun stepExpandSpring(tSec: Float): Float {
        if (tSec <= 0f) return 0f
        val k = 280.0
        val d = 26.0
        val omega0 = sqrt(k)
        val zeta = d / (2.0 * omega0)
        val root = sqrt(1.0 - zeta * zeta)
        val omegaD = omega0 * root
        val t = tSec.toDouble()
        val env = exp(-zeta * omega0 * t)
        val pos = 1.0 - env * (cos(omegaD * t) + (zeta / root) * sin(omegaD * t))
        return pos.toFloat()
    }

    fun sampleEntrance(elapsedMsInput: Float, itemCount: Int): DockEntranceFrame {
        val elapsedMs = elapsedMsInput.coerceAtLeast(0f)
        val finished = elapsedMs >= TOTAL_ENTER_MS

        val popT = (elapsedMs / BALL_POP_MS).coerceIn(0f, 1f)
        val popEased = easeOutBack(popT)
        val height = if (finished) {
            DOCK_HEIGHT_DP
        } else {
            (24f + (DOCK_BALL_SIZE_DP - 24f) * popEased).coerceAtLeast(20f)
        }

        val riseEased = easeOutCubic((elapsedMs / BALL_RISE_MS).coerceIn(0f, 1f))
        val dockOffsetY = if (finished) 0f else 14f * (1f - riseEased)

        val dockOpacity = easeOutCubic((elapsedMs / 140f).coerceIn(0f, 1f))

        val dotOpacity = when {
            elapsedMs < 120f -> easeOutCubic((elapsedMs / 120f).coerceIn(0f, 1f))
            elapsedMs < 140f -> 1f
            elapsedMs < 250f -> 1f - easeOutCubic(((elapsedMs - 140f) / 110f).coerceIn(0f, 1f))
            else -> 0f
        }

        val width: Float
        val radius: Float
        if (finished) {
            width = DOCK_EXPANDED_WIDTH_DP
            radius = DOCK_EXPANDED_RADIUS_DP
        } else if (elapsedMs < EXPAND_START_MS) {
            width = height
            radius = height * 0.5f
        } else {
            val springDt = (elapsedMs - EXPAND_START_MS) / 1000f
            val expandProgress = stepExpandSpring(springDt)
            width = (DOCK_BALL_SIZE_DP + (DOCK_EXPANDED_WIDTH_DP - DOCK_BALL_SIZE_DP) * expandProgress)
                .coerceAtLeast(height)
            val morph = expandProgress.coerceIn(0f, 1f)
            val startRadius = height * 0.5f
            radius = startRadius + (DOCK_EXPANDED_RADIUS_DP - startRadius) * morph
        }

        val items = ArrayList<DockItemAnim>(itemCount)
        for (i in 0 until itemCount) {
            val start = STAGGER_START_MS + i * STAGGER_STEP_MS
            val t = if (finished) 1f else ((elapsedMs - start) / ITEM_FADE_MS).coerceIn(0f, 1f)
            val eased = easeOutCubic(t)
            items.add(
                DockItemAnim(
                    opacity = eased,
                    offsetYDp = 5f * (1f - eased),
                ),
            )
        }

        val indicatorOpacity = if (finished) {
            1f
        } else {
            easeOutCubic(((elapsedMs - STAGGER_START_MS) / 260f).coerceIn(0f, 1f))
        }

        return DockEntranceFrame(
            widthDp = width,
            heightDp = height,
            radiusDp = radius,
            dockOffsetYDp = dockOffsetY,
            dockOpacity = dockOpacity,
            dotOpacity = dotOpacity,
            indicatorOpacity = indicatorOpacity,
            items = items,
            finished = finished,
        )
    }

    fun indicatorRect(currentXDp: Float, targetXDp: Float): IndicatorRect {
        val delta = abs(targetXDp - currentXDp)
        val stretch = min(delta * 0.12f, 6f)
        val squeeze = min(stretch * 0.25f, 1.5f)
        val left = currentXDp - stretch * 0.5f
        val top = squeeze * 0.5f
        val width = ITEM_SIZE_DP + stretch
        val height = ITEM_SIZE_DP - squeeze
        return IndicatorRect(
            leftDp = left,
            topDp = top,
            widthDp = width,
            heightDp = height,
        )
    }
}
