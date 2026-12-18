package dev.moicr.bodoque.ui.components.dock

import android.os.Build
import androidx.annotation.DrawableRes
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asComposeRenderEffect
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.moicr.bodoque.R
import dev.moicr.bodoque.ui.screens.customerdetail.CustomerTab
import dev.moicr.bodoque.ui.screens.settings.SettingsView
import dev.moicr.bodoque.ui.theme.BodoqueTheme

enum class TopRoute(
    val route: String,
    val label: String,
    @param:DrawableRes val iconRes: Int,
) {
    Home("home", "Inicio", R.drawable.ic_house),
    Customers("customers", "Clientes", R.drawable.ic_user),
    Invoices("invoices", "Facturas", R.drawable.ic_file_text),
    Products("products", "Productos", R.drawable.ic_package),
}

sealed interface DockMode {
    data class App(
        val activeRoute: TopRoute,
        val onNavigate: (TopRoute) -> Unit,
        val onOpenSettings: () -> Unit,
    ) : DockMode

    data class Customer(
        val activeTab: CustomerTab,
        val invoicesCount: Int,
        val onSelectTab: (CustomerTab) -> Unit,
        val onBack: () -> Unit,
    ) : DockMode
}

@Composable
fun FloatingDock(
    mode: DockMode,
    entranceKey: Any,
    modifier: Modifier = Modifier,
    settingsOpen: Boolean = false,
    settingsView: SettingsView = SettingsView.Menu,
    isAdmin: Boolean = false,
    onDismissSettings: () -> Unit = {},
    settingsContent: @Composable () -> Unit = {},
) {
    val colors = BodoqueTheme.colors
    val haptic = LocalHapticFeedback.current
    val config = LocalConfiguration.current
    val maxWidthDp = (config.screenWidthDp - 24).coerceAtLeast(280)
    val maxHeightDp = (config.screenHeightDp - 120).coerceAtLeast(320)

    var elapsedMs by remember(entranceKey) { mutableFloatStateOf(0f) }
    LaunchedEffect(entranceKey) {
        elapsedMs = 0f
        var startNanos = 0L
        while (elapsedMs < DockMotion.TOTAL_ENTER_MS) {
            withFrameNanos { frameNanos ->
                if (startNanos == 0L) startNanos = frameNanos
                elapsedMs = ((frameNanos - startNanos) / 1_000_000f)
                    .coerceAtMost(DockMotion.TOTAL_ENTER_MS)
            }
        }
    }

    val entrance = DockMotion.sampleEntrance(elapsedMs, DockMotion.ENTRANCE_SLOT_COUNT)
    val settledTargetWidthDp = if (settingsOpen) {
        when (settingsView) {
            SettingsView.Menu -> 380
            SettingsView.Profile -> 400
            SettingsView.Users -> 420
            SettingsView.UserForm -> 400
        }.coerceAtMost(maxWidthDp).dp
    } else {
        when (mode) {
            is DockMode.App -> DockMotion.DOCK_EXPANDED_WIDTH_DP.dp
            is DockMode.Customer -> DockMotion.CUSTOMER_DOCK_WIDTH_DP.dp
        }
    }
    val settledTargetHeightDp = if (settingsOpen) {
        when (settingsView) {
            SettingsView.Menu -> if (isAdmin) 382 else 326
            SettingsView.Profile -> 520
            SettingsView.Users -> 470
            SettingsView.UserForm -> 520
        }.coerceAtMost(maxHeightDp).dp
    } else {
        DockMotion.DOCK_HEIGHT_DP.dp
    }
    val settledRadiusDp = if (settingsOpen) 28.dp else DockMotion.DOCK_EXPANDED_RADIUS_DP.dp

    val morphSpring = spring<androidx.compose.ui.unit.Dp>(stiffness = 290f, dampingRatio = 0.80f)
    val morphedWidth by animateDpAsState(
        targetValue = settledTargetWidthDp,
        animationSpec = morphSpring,
        label = "dock_mode_width",
    )
    val morphedHeight by animateDpAsState(
        targetValue = settledTargetHeightDp,
        animationSpec = morphSpring,
        label = "dock_mode_height",
    )
    val morphedRadius by animateDpAsState(
        targetValue = settledRadiusDp,
        animationSpec = morphSpring,
        label = "dock_mode_radius",
    )
    val scrimAlpha by animateFloatAsState(
        targetValue = if (settingsOpen) 0.48f else 0f,
        animationSpec = tween(220),
        label = "dock_scrim_alpha",
    )

    val displayWidth = if (entrance.finished) morphedWidth else entrance.widthDp.dp
    val displayHeight = if (entrance.finished) morphedHeight else entrance.heightDp.dp
    val displayRadius = if (entrance.finished) morphedRadius else entrance.radiusDp.dp
    val dockShape = RoundedCornerShape(displayRadius)

    Box(modifier = modifier.fillMaxSize()) {
        if (scrimAlpha > 0.01f) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .background(Color.Black.copy(alpha = scrimAlpha))
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = onDismissSettings,
                    ),
            )
        }

        Box(
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .fillMaxWidth()
                .navigationBarsPadding()
                .imePadding()
                .padding(bottom = 14.dp),
            contentAlignment = Alignment.BottomCenter,
        ) {
            Box(
                modifier = Modifier
                    .graphicsLayer {
                        translationY = entrance.dockOffsetYDp.dp.toPx()
                        alpha = entrance.dockOpacity
                    }
                    .width(displayWidth)
                    .height(displayHeight)
                    .shadow(
                        elevation = if (settingsOpen) 24.dp else if (colors.isDark) 18.dp else 12.dp,
                        shape = dockShape,
                        clip = false,
                    )
                    .clip(dockShape)
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = {},
                    ),
            ) {
                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .graphicsLayer {
                            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                                renderEffect = android.graphics.RenderEffect.createBlurEffect(
                                    28f,
                                    28f,
                                    android.graphics.Shader.TileMode.CLAMP,
                                ).asComposeRenderEffect()
                            }
                        }
                        .background(
                            if (settingsOpen) {
                                colors.dockBackground.copy(alpha = if (colors.isDark) 0.96f else 0.97f)
                            } else {
                                colors.dockBackground
                            },
                        ),
                )

                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .border(1.dp, colors.dockBorder, dockShape),
                )

                if (entrance.dotOpacity > 0.01f) {
                    Box(
                        modifier = Modifier
                            .align(Alignment.Center)
                            .size(10.dp)
                            .alpha(entrance.dotOpacity)
                            .clip(CircleShape)
                            .background(colors.accent),
                    )
                }

                if (entrance.widthDp > DockMotion.DOCK_BALL_SIZE_DP + 16f) {
                    AnimatedContent(
                        targetState = if (settingsOpen) 2 else if (mode is DockMode.Customer) 1 else 0,
                        transitionSpec = {
                            (fadeIn(tween(190, delayMillis = 50)) + scaleIn(initialScale = 0.95f, animationSpec = tween(200)))
                                .togetherWith(fadeOut(tween(120)))
                        },
                        label = "dock_mode_content",
                        modifier = Modifier.fillMaxSize(),
                    ) { slot ->
                        when (slot) {
                            2 -> settingsContent()
                            1 -> {
                                val custMode = mode as? DockMode.Customer
                                if (custMode != null) {
                                    CustomerDockContent(
                                        mode = custMode,
                                        onHaptic = { haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove) },
                                    )
                                }
                            }
                            else -> {
                                val appMode = mode as? DockMode.App
                                if (appMode != null) {
                                    AppDockContent(
                                        mode = appMode,
                                        entrance = entrance,
                                        onHaptic = { haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove) },
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun AppDockContent(
    mode: DockMode.App,
    entrance: DockEntranceFrame,
    onHaptic: () -> Unit,
) {
    val colors = BodoqueTheme.colors
    val activeIdx = TopRoute.entries.indexOf(mode.activeRoute).coerceAtLeast(0)
    val targetXDp = activeIdx * DockMotion.ITEM_STRIDE_DP

    val animatedIndicatorX by animateFloatAsState(
        targetValue = targetXDp,
        animationSpec = spring(stiffness = 380f, dampingRatio = 0.78f),
        label = "app_dock_indicator_x",
    )
    val rect = DockMotion.indicatorRect(animatedIndicatorX, targetXDp)

    Row(
        modifier = Modifier
            .fillMaxSize()
            .padding(DockMotion.DOCK_PADDING_DP.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .width(DockMotion.NAV_CONTAINER_WIDTH_DP.dp)
                .height(DockMotion.ITEM_SIZE_DP.dp),
        ) {
            IndicatorPill(rect = rect, opacity = entrance.indicatorOpacity)

            Row(
                horizontalArrangement = Arrangement.spacedBy(DockMotion.ITEM_GAP_DP.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                TopRoute.entries.forEachIndexed { idx, item ->
                    val itemAnim = entrance.items.getOrElse(idx) { DockItemAnim(1f, 0f) }
                    val isSelected = idx == activeIdx
                    val tint by animateColorAsState(
                        targetValue = if (isSelected) colors.primaryForeground else colors.mutedForeground,
                        label = "app_dock_tint_$idx",
                    )
                    DockIconTile(
                        iconRes = item.iconRes,
                        contentDescription = item.label,
                        tint = tint,
                        opacity = itemAnim.opacity,
                        offsetYDp = itemAnim.offsetYDp,
                        onClick = {
                            onHaptic()
                            mode.onNavigate(item)
                        },
                    )
                }
            }
        }

        val divAnim = entrance.items.getOrElse(DockMotion.NAV_COUNT) { DockItemAnim(1f, 0f) }
        DockDivider(opacity = divAnim.opacity)

        val settingsAnim = entrance.items.getOrElse(DockMotion.NAV_COUNT + 1) { DockItemAnim(1f, 0f) }
        DockIconTile(
            iconRes = R.drawable.ic_settings,
            contentDescription = "Ajustes",
            tint = colors.mutedForeground,
            opacity = settingsAnim.opacity,
            offsetYDp = settingsAnim.offsetYDp,
            onClick = {
                onHaptic()
                mode.onOpenSettings()
            },
        )
    }
}

@Composable
private fun CustomerDockContent(
    mode: DockMode.Customer,
    onHaptic: () -> Unit,
) {
    val colors = BodoqueTheme.colors
    val activeIdx = CustomerTab.entries.indexOf(mode.activeTab).coerceAtLeast(0)
    val targetXDp = activeIdx * DockMotion.ITEM_STRIDE_DP

    val animatedIndicatorX by animateFloatAsState(
        targetValue = targetXDp,
        animationSpec = spring(stiffness = 380f, dampingRatio = 0.78f),
        label = "customer_dock_indicator_x",
    )
    val rect = DockMotion.indicatorRect(animatedIndicatorX, targetXDp)

    Row(
        modifier = Modifier
            .fillMaxSize()
            .padding(DockMotion.DOCK_PADDING_DP.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DockIconTile(
            iconRes = R.drawable.ic_arrow_left,
            contentDescription = "Volver a clientes",
            tint = colors.titleForeground,
            opacity = 1f,
            offsetYDp = 0f,
            onClick = {
                onHaptic()
                mode.onBack()
            },
        )

        DockDivider(opacity = 1f)

        Box(
            modifier = Modifier
                .width(DockMotion.CUSTOMER_NAV_CONTAINER_WIDTH_DP.dp)
                .height(DockMotion.ITEM_SIZE_DP.dp),
        ) {
            IndicatorPill(rect = rect, opacity = 1f)

            Row(
                horizontalArrangement = Arrangement.spacedBy(DockMotion.ITEM_GAP_DP.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                CustomerTab.entries.forEachIndexed { idx, tab ->
                    val isSelected = idx == activeIdx
                    val iconRes = when (tab) {
                        CustomerTab.Overview -> R.drawable.ic_house
                        CustomerTab.Purchases -> R.drawable.ic_package
                        CustomerTab.Invoices -> R.drawable.ic_file_text
                    }
                    val tint by animateColorAsState(
                        targetValue = if (isSelected) colors.primaryForeground else colors.mutedForeground,
                        label = "cust_dock_tint_$idx",
                    )
                    DockIconTile(
                        iconRes = iconRes,
                        contentDescription = tab.label,
                        tint = tint,
                        opacity = 1f,
                        offsetYDp = 0f,
                        badgeCount = if (tab == CustomerTab.Invoices) mode.invoicesCount else 0,
                        badgeSelected = isSelected,
                        onClick = {
                            onHaptic()
                            mode.onSelectTab(tab)
                        },
                    )
                }
            }
        }
    }
}

@Composable
private fun IndicatorPill(rect: IndicatorRect, opacity: Float) {
    val colors = BodoqueTheme.colors
    Box(
        modifier = Modifier
            .offset {
                IntOffset(
                    x = rect.leftDp.dp.roundToPx(),
                    y = rect.topDp.dp.roundToPx(),
                )
            }
            .width(rect.widthDp.dp)
            .height(rect.heightDp.dp)
            .alpha(opacity)
            .clip(RoundedCornerShape(DockMotion.ITEM_RADIUS_DP.dp))
            .background(colors.dockIndicator)
            .border(
                width = 1.dp,
                color = colors.primaryBorder.copy(alpha = 0.45f),
                shape = RoundedCornerShape(DockMotion.ITEM_RADIUS_DP.dp),
            ),
    )
}

@Composable
private fun DockDivider(opacity: Float) {
    val colors = BodoqueTheme.colors
    Box(
        modifier = Modifier
            .width(DockMotion.DIVIDER_BLOCK_WIDTH_DP.dp)
            .height(DockMotion.ITEM_SIZE_DP.dp)
            .alpha(opacity),
        contentAlignment = Alignment.Center,
    ) {
        Box(
            modifier = Modifier
                .width(1.dp)
                .height(22.dp)
                .background(colors.border.copy(alpha = 0.8f)),
        )
    }
}

@Composable
private fun DockIconTile(
    @DrawableRes iconRes: Int,
    contentDescription: String,
    tint: Color,
    opacity: Float,
    offsetYDp: Float,
    badgeCount: Int = 0,
    badgeSelected: Boolean = false,
    onClick: () -> Unit,
) {
    val colors = BodoqueTheme.colors
    val pulseScale = remember { Animatable(1f) }
    val interactionSource = remember { MutableInteractionSource() }

    Box(
        modifier = Modifier
            .size(DockMotion.ITEM_SIZE_DP.dp)
            .graphicsLayer {
                alpha = opacity
                translationY = offsetYDp.dp.toPx()
                scaleX = pulseScale.value
                scaleY = pulseScale.value
            }
            .clip(RoundedCornerShape(DockMotion.ITEM_RADIUS_DP.dp))
            .clickable(
                interactionSource = interactionSource,
                indication = null,
                onClick = onClick,
            ),
        contentAlignment = Alignment.Center,
    ) {
        Icon(
            painter = painterResource(iconRes),
            contentDescription = contentDescription,
            tint = tint,
            modifier = Modifier.size(DockMotion.ICON_SIZE_DP.dp),
        )

        if (badgeCount > 0) {
            Box(
                modifier = Modifier
                    .align(Alignment.TopEnd)
                    .padding(top = 4.dp, end = 4.dp)
                    .clip(CircleShape)
                    .background(if (badgeSelected) colors.accent else colors.primary)
                    .padding(horizontal = 4.dp, vertical = 1.dp),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = badgeCount.toString(),
                    style = MaterialTheme.typography.labelSmall.copy(
                        fontSize = 9.sp,
                        fontWeight = FontWeight.Bold,
                        lineHeight = 10.sp,
                    ),
                    color = if (badgeSelected) colors.accentForeground else colors.primaryForeground,
                )
            }
        }
    }
}
