package dev.moicr.bodoque.ui.theme

import android.app.Activity
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.SideEffect
import androidx.compose.ui.platform.LocalView
import androidx.core.view.WindowCompat

private val DarkColorScheme = darkColorScheme(
    primary = DarkBodoqueColors.primary,
    onPrimary = DarkBodoqueColors.primaryForeground,
    secondary = DarkBodoqueColors.secondary,
    onSecondary = DarkBodoqueColors.secondaryForeground,
    tertiary = DarkBodoqueColors.accent,
    onTertiary = DarkBodoqueColors.accentForeground,
    background = DarkBodoqueColors.background,
    onBackground = DarkBodoqueColors.foreground,
    surface = DarkBodoqueColors.surface,
    onSurface = DarkBodoqueColors.foreground,
    surfaceVariant = DarkBodoqueColors.muted,
    onSurfaceVariant = DarkBodoqueColors.mutedForeground,
    outline = DarkBodoqueColors.border,
    error = DarkBodoqueColors.danger,
    onError = DarkBodoqueColors.dangerForeground,
)

private val LightColorScheme = lightColorScheme(
    primary = LightBodoqueColors.primary,
    onPrimary = LightBodoqueColors.primaryForeground,
    secondary = LightBodoqueColors.secondary,
    onSecondary = LightBodoqueColors.secondaryForeground,
    tertiary = LightBodoqueColors.accent,
    onTertiary = LightBodoqueColors.accentForeground,
    background = LightBodoqueColors.background,
    onBackground = LightBodoqueColors.foreground,
    surface = LightBodoqueColors.surface,
    onSurface = LightBodoqueColors.foreground,
    surfaceVariant = LightBodoqueColors.muted,
    onSurfaceVariant = LightBodoqueColors.mutedForeground,
    outline = LightBodoqueColors.border,
    error = LightBodoqueColors.danger,
    onError = LightBodoqueColors.dangerForeground,
)

object BodoqueTheme {
    val colors: BodoqueColors
        @Composable
        get() = LocalBodoqueColors.current
}

@Composable
fun BodoqueTheme(
    darkTheme: Boolean = true,
    content: @Composable () -> Unit,
) {
    val colors = if (darkTheme) DarkBodoqueColors else LightBodoqueColors
    val colorScheme = if (darkTheme) DarkColorScheme else LightColorScheme

    val view = LocalView.current
    if (!view.isInEditMode) {
        SideEffect {
            val window = (view.context as? Activity)?.window ?: return@SideEffect
            val controller = WindowCompat.getInsetsController(window, view)
            controller.isAppearanceLightStatusBars = !darkTheme
            controller.isAppearanceLightNavigationBars = !darkTheme
        }
    }

    CompositionLocalProvider(LocalBodoqueColors provides colors) {
        MaterialTheme(
            colorScheme = colorScheme,
            typography = Typography,
            content = content,
        )
    }
}
