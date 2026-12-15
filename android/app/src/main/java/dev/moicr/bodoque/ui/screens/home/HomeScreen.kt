package dev.moicr.bodoque.ui.screens.home

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.dp
import dev.moicr.bodoque.R
import dev.moicr.bodoque.data.api.AuthUser
import dev.moicr.bodoque.ui.components.BodoqueCard
import dev.moicr.bodoque.ui.components.dock.TopRoute
import dev.moicr.bodoque.ui.theme.BodoqueTheme

@Composable
fun HomeScreen(
    user: AuthUser,
    onNavigate: (TopRoute) -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = BodoqueTheme.colors

    LazyColumn(
        modifier = modifier
            .fillMaxSize()
            .background(colors.background)
            .statusBarsPadding(),
        contentPadding = PaddingValues(
            start = 20.dp,
            end = 20.dp,
            top = 20.dp,
            bottom = 112.dp,
        ),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        item {
            Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text(
                    text = "Inicio",
                    style = MaterialTheme.typography.headlineMedium,
                    color = colors.titleForeground,
                )
                Text(
                    text = "Hola, ${user.displayName()}",
                    style = MaterialTheme.typography.bodyMedium,
                    color = colors.mutedForeground,
                )
            }
            Spacer(modifier = Modifier.height(6.dp))
        }

        item {
            HomeShortcutCard(
                title = "Clientes",
                subtitle = "Gestiona clientes, compras, entregas y abonos",
                iconRes = R.drawable.ic_user,
                accentTint = colors.accent,
                onClick = { onNavigate(TopRoute.Customers) },
            )
        }

        item {
            HomeShortcutCard(
                title = "Facturas",
                subtitle = "Cortes globales 2×2, descarga e impresión PDF",
                iconRes = R.drawable.ic_file_text,
                accentTint = colors.success,
                onClick = { onNavigate(TopRoute.Invoices) },
            )
        }

        item {
            HomeShortcutCard(
                title = "Productos",
                subtitle = "Catálogo, variantes, códigos y precios base",
                iconRes = R.drawable.ic_package,
                accentTint = colors.warning,
                onClick = { onNavigate(TopRoute.Products) },
            )
        }
    }
}

@Composable
private fun HomeShortcutCard(
    title: String,
    subtitle: String,
    iconRes: Int,
    accentTint: androidx.compose.ui.graphics.Color,
    onClick: () -> Unit,
) {
    val colors = BodoqueTheme.colors
    BodoqueCard(onClick = onClick) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Box(
                modifier = Modifier
                    .size(44.dp)
                    .clip(RoundedCornerShape(14.dp))
                    .background(accentTint.copy(alpha = 0.14f)),
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    painter = painterResource(iconRes),
                    contentDescription = null,
                    tint = accentTint,
                    modifier = Modifier.size(20.dp),
                )
            }
            Column(
                modifier = Modifier.weight(1f),
                verticalArrangement = Arrangement.spacedBy(2.dp),
            ) {
                Text(
                    text = title,
                    style = MaterialTheme.typography.titleMedium,
                    color = colors.titleForeground,
                )
                Text(
                    text = subtitle,
                    style = MaterialTheme.typography.bodySmall,
                    color = colors.mutedForeground,
                )
            }
            Icon(
                painter = painterResource(R.drawable.ic_chevron_right),
                contentDescription = null,
                tint = colors.mutedForeground,
                modifier = Modifier.size(18.dp),
            )
        }
    }
}
