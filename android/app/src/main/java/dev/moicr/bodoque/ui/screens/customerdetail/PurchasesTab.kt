package dev.moicr.bodoque.ui.screens.customerdetail

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import dev.moicr.bodoque.R
import dev.moicr.bodoque.data.api.PurchaseItem
import dev.moicr.bodoque.data.store.CachedCustomerDetail
import dev.moicr.bodoque.ui.components.ActionMenuEntry
import dev.moicr.bodoque.ui.components.BodoqueActionMenu
import dev.moicr.bodoque.ui.components.BodoqueBadge
import dev.moicr.bodoque.ui.components.BodoqueCard
import dev.moicr.bodoque.ui.components.BodoqueIconButton
import dev.moicr.bodoque.ui.components.BodoquePrimaryButton
import dev.moicr.bodoque.ui.components.formatColones
import dev.moicr.bodoque.ui.components.isPositiveAmount
import dev.moicr.bodoque.ui.theme.BodoqueTheme

@Composable
fun PurchasesTab(
    detail: CachedCustomerDetail,
    busyPurchaseId: String?,
    onAddPurchase: () -> Unit,
    onPayPurchase: (PurchaseItem) -> Unit,
    onMarkPurchasePaid: (PurchaseItem) -> Unit,
    onToggleDelivered: (PurchaseItem) -> Unit,
    onDeletePurchase: (PurchaseItem) -> Unit,
) {
    val colors = BodoqueTheme.colors
    val purchases = detail.purchases

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(
            start = 18.dp,
            end = 18.dp,
            top = 6.dp,
            bottom = 112.dp,
        ),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                val totalCount = purchases.size
                val label = if (totalCount == 1) {
                    "1 producto comprado en total"
                } else {
                    "$totalCount productos comprados en total"
                }
                Text(
                    text = label,
                    style = MaterialTheme.typography.bodySmall,
                    color = colors.mutedForeground,
                )
                BodoqueIconButton(
                    iconRes = R.drawable.ic_plus,
                    contentDescription = "Agregar compra",
                    onClick = onAddPurchase,
                    primary = true,
                    size = 38.dp,
                    iconSize = 16.dp,
                )
            }
        }

        if (purchases.isEmpty()) {
            item {
                BodoqueCard {
                    Column(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Text(
                            text = "Sin compras registradas",
                            style = MaterialTheme.typography.titleMedium,
                            color = colors.titleForeground,
                        )
                        Text(
                            text = "Agrega productos desde el catálogo con el botón +.",
                            style = MaterialTheme.typography.bodySmall,
                            color = colors.mutedForeground,
                        )
                        Spacer(modifier = Modifier.height(4.dp))
                        BodoquePrimaryButton(
                            text = "Agregar compra",
                            onClick = onAddPurchase,
                        )
                    }
                }
            }
        } else {
            items(
                items = purchases,
                key = { it.id },
            ) { item ->
                PurchaseCard(
                    item = item,
                    isBusy = busyPurchaseId == item.id,
                    onPay = { onPayPurchase(item) },
                    onMarkPaid = { onMarkPurchasePaid(item) },
                    onToggleDelivered = { onToggleDelivered(item) },
                    onDelete = { onDeletePurchase(item) },
                )
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun PurchaseCard(
    item: PurchaseItem,
    isBusy: Boolean,
    onPay: () -> Unit,
    onMarkPaid: () -> Unit,
    onToggleDelivered: () -> Unit,
    onDelete: () -> Unit,
) {
    val colors = BodoqueTheme.colors
    val hasRemaining = isPositiveAmount(item.remainingAmount)
    val metaParts = buildList {
        add("${item.quantity} × ${formatColones(item.unitPrice)}")
        add(item.purchasedAt.take(10))
        item.productCode?.takeIf { it.isNotBlank() }?.let { add(it) }
        item.variantLabel?.takeIf { it.isNotBlank() }?.let { add(it) }
    }.joinToString(" · ")

    val menuItems = buildList {
        if (hasRemaining) {
            add(
                ActionMenuEntry(
                    label = "Abonar",
                    iconRes = R.drawable.ic_hand_coins,
                    onClick = onPay,
                ),
            )
            add(
                ActionMenuEntry(
                    label = "Marcar pagado",
                    iconRes = R.drawable.ic_check,
                    onClick = onMarkPaid,
                ),
            )
        }
        add(
            ActionMenuEntry(
                label = if (item.isDelivered) "Marcar pendiente" else "Marcar entregado",
                iconRes = R.drawable.ic_package,
                onClick = onToggleDelivered,
            ),
        )
        if (item.invoiceId == null) {
            add(
                ActionMenuEntry(
                    label = "Eliminar compra",
                    iconRes = R.drawable.ic_trash,
                    isDestructive = true,
                    onClick = onDelete,
                ),
            )
        }
    }

    BodoqueCard {
        Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.Top,
            ) {
                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(3.dp),
                ) {
                    Text(
                        text = item.description,
                        style = MaterialTheme.typography.titleMedium,
                        color = colors.titleForeground,
                    )
                    Text(
                        text = metaParts,
                        style = MaterialTheme.typography.bodySmall,
                        color = colors.mutedForeground,
                    )
                    if (!item.note.isNullOrBlank()) {
                        Text(
                            text = item.note,
                            style = MaterialTheme.typography.bodySmall,
                            color = colors.accent,
                        )
                    }
                }
                BodoqueActionMenu(items = menuItems, busy = isBusy)
            }

            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                val invLabel = if (item.invoiceNumber != null) {
                    val statusTag = when (item.invoiceStatus) {
                        "paid" -> "Pagada"
                        "partial" -> "Abonada"
                        else -> "Pendiente"
                    }
                    "Factura #${item.invoiceNumber} · $statusTag"
                } else {
                    "Sin facturar"
                }
                val invColor = when (item.invoiceStatus) {
                    "paid" -> colors.success
                    "partial" -> colors.accent
                    null -> colors.mutedForeground
                    else -> colors.warning
                }
                BodoqueBadge(
                    text = invLabel,
                    textColor = invColor,
                    backgroundColor = invColor.copy(alpha = 0.14f),
                )

                val (payText, payColor) = when (item.paymentStatus) {
                    "paid" -> "Pagado" to colors.success
                    "partial" -> "Abonado" to colors.accent
                    else -> "Debe" to colors.warning
                }
                BodoqueBadge(
                    text = payText,
                    textColor = payColor,
                    backgroundColor = payColor.copy(alpha = 0.14f),
                )

                BodoqueBadge(
                    text = if (item.isDelivered) "Entregado" else "Pendiente entrega",
                    textColor = if (item.isDelivered) colors.success else colors.mutedForeground,
                    backgroundColor = if (item.isDelivered) {
                        colors.success.copy(alpha = 0.14f)
                    } else {
                        colors.muted
                    },
                    borderColor = colors.border.copy(alpha = 0.6f),
                )
            }

            HorizontalDivider(color = colors.border.copy(alpha = 0.55f))

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                PurchaseMoneyCell("Total", formatColones(item.lineTotal), colors.titleForeground)
                PurchaseMoneyCell("Abonado", formatColones(item.paidAmount), colors.mutedForeground)
                PurchaseMoneyCell(
                    "Debe",
                    formatColones(item.remainingAmount),
                    if (hasRemaining) colors.warning else colors.success,
                )
            }
        }
    }
}

@Composable
private fun PurchaseMoneyCell(label: String, value: String, valueColor: Color) {
    val colors = BodoqueTheme.colors
    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
        Text(
            text = label,
            style = MaterialTheme.typography.labelSmall,
            color = colors.mutedForeground,
        )
        Text(
            text = value,
            style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.SemiBold),
            color = valueColor,
        )
    }
}
