package dev.moicr.bodoque.ui.screens.settings

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.dp
import dev.moicr.bodoque.R
import dev.moicr.bodoque.data.api.AuthUser
import dev.moicr.bodoque.ui.components.BodoqueBadge
import dev.moicr.bodoque.ui.components.BodoqueCard
import dev.moicr.bodoque.ui.components.BodoqueModalSheet
import dev.moicr.bodoque.ui.components.BodoqueSecondaryButton
import dev.moicr.bodoque.ui.theme.BodoqueTheme

@Composable
fun SettingsSheet(
    user: AuthUser,
    isDark: Boolean,
    onToggleTheme: (Boolean) -> Unit,
    onLogout: () -> Unit,
    onDismiss: () -> Unit,
) {
    val colors = BodoqueTheme.colors

    BodoqueModalSheet(
        title = "Ajustes",
        subtitle = "Cuenta y apariencia de Bodoque",
        onDismiss = onDismiss,
        footer = {
            BodoqueSecondaryButton(
                text = "Cerrar sesión",
                onClick = {
                    onDismiss()
                    onLogout()
                },
                danger = true,
                modifier = Modifier.fillMaxWidth(),
            )
        },
    ) {
        BodoqueCard(cornerRadius = 18.dp, contentPadding = 16.dp) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Box(
                    modifier = Modifier
                        .size(42.dp)
                        .clip(RoundedCornerShape(14.dp))
                        .background(colors.primary.copy(alpha = 0.2f)),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        painter = painterResource(R.drawable.ic_user),
                        contentDescription = null,
                        tint = colors.accent,
                        modifier = Modifier.size(20.dp),
                    )
                }
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = user.displayName(),
                        style = MaterialTheme.typography.titleSmall,
                        color = colors.titleForeground,
                    )
                    Text(
                        text = user.email,
                        style = MaterialTheme.typography.bodySmall,
                        color = colors.mutedForeground,
                    )
                }
                BodoqueBadge(
                    text = user.role.uppercase(),
                    textColor = colors.accent,
                    backgroundColor = colors.accent.copy(alpha = 0.14f),
                )
            }
        }

        BodoqueCard(cornerRadius = 18.dp, contentPadding = 16.dp) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Box(
                        modifier = Modifier
                            .size(36.dp)
                            .clip(RoundedCornerShape(10.dp))
                            .background(colors.muted),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(
                            painter = painterResource(
                                if (isDark) R.drawable.ic_moon else R.drawable.ic_sun,
                            ),
                            contentDescription = null,
                            tint = colors.accent,
                            modifier = Modifier.size(18.dp),
                        )
                    }
                    Column {
                        Text(
                            text = "Modo oscuro",
                            style = MaterialTheme.typography.titleSmall,
                            color = colors.titleForeground,
                        )
                        Text(
                            text = if (isDark) "Tema oscuro integrado activo" else "Tema claro integrado activo",
                            style = MaterialTheme.typography.bodySmall,
                            color = colors.mutedForeground,
                        )
                    }
                }
                Switch(
                    checked = isDark,
                    onCheckedChange = onToggleTheme,
                    colors = SwitchDefaults.colors(
                        checkedThumbColor = colors.primaryForeground,
                        checkedTrackColor = colors.primary,
                        uncheckedThumbColor = colors.mutedForeground,
                        uncheckedTrackColor = colors.muted,
                        uncheckedBorderColor = colors.border,
                    ),
                )
            }
        }
    }
}
