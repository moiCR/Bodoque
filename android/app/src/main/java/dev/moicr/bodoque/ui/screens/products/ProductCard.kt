package dev.moicr.bodoque.ui.screens.products

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import dev.moicr.bodoque.R
import dev.moicr.bodoque.data.api.Product
import dev.moicr.bodoque.ui.components.ActionMenuEntry
import dev.moicr.bodoque.ui.components.BodoqueActionMenu
import dev.moicr.bodoque.ui.components.BodoqueBadge
import dev.moicr.bodoque.ui.components.BodoqueCard
import dev.moicr.bodoque.ui.components.formatColones
import dev.moicr.bodoque.ui.theme.BodoqueTheme

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ProductCard(
    product: Product,
    isBusy: Boolean,
    onEdit: () -> Unit,
    onToggleActive: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = BodoqueTheme.colors
    val variant = product.variantSummary()

    val menuItems = listOf(
        ActionMenuEntry(
            label = "Editar producto",
            iconRes = R.drawable.ic_pencil,
            onClick = onEdit,
        ),
        ActionMenuEntry(
            label = if (product.isActive) "Desactivar" else "Reactivar",
            iconRes = if (product.isActive) R.drawable.ic_trash else R.drawable.ic_check,
            isDestructive = product.isActive,
            onClick = onToggleActive,
        ),
    )

    BodoqueCard(onClick = onEdit, modifier = modifier) {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.Top,
            ) {
                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    Text(
                        text = product.name,
                        style = MaterialTheme.typography.titleMedium,
                        color = colors.titleForeground,
                    )
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        BodoqueBadge(
                            text = product.code,
                            textColor = colors.accent,
                            backgroundColor = colors.accent.copy(alpha = 0.14f),
                        )
                        BodoqueBadge(
                            text = if (product.isActive) "Activo" else "Inactivo",
                            textColor = if (product.isActive) colors.success else colors.mutedForeground,
                            backgroundColor = if (product.isActive) {
                                colors.success.copy(alpha = 0.14f)
                            } else {
                                colors.mutedForeground.copy(alpha = 0.14f)
                            },
                        )
                    }
                }
                BodoqueActionMenu(items = menuItems, busy = isBusy)
            }

            if (variant.isNotEmpty()) {
                Text(
                    text = variant,
                    style = MaterialTheme.typography.bodySmall,
                    color = colors.mutedForeground,
                )
            }

            HorizontalDivider(color = colors.border.copy(alpha = 0.55f))

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = "Precio base",
                    style = MaterialTheme.typography.labelSmall,
                    color = colors.mutedForeground,
                )
                Text(
                    text = formatColones(product.defaultPrice),
                    style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                    color = colors.titleForeground,
                )
            }
        }
    }
}
