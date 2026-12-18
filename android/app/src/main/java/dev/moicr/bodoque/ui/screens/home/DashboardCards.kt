package dev.moicr.bodoque.ui.screens.home

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.moicr.bodoque.R
import dev.moicr.bodoque.data.api.DashboardInvoiceItem
import dev.moicr.bodoque.data.api.DashboardPaymentItem
import dev.moicr.bodoque.data.api.DashboardPurchaseItem
import dev.moicr.bodoque.ui.components.BodoqueCard
import dev.moicr.bodoque.ui.components.BodoqueSkeletonBar
import dev.moicr.bodoque.ui.components.formatColones
import dev.moicr.bodoque.ui.components.isPositiveAmount
import dev.moicr.bodoque.ui.theme.BodoqueTheme

private fun shortDate(raw: String): String {
    val trimmed = raw.trim()
    return when {
        trimmed.length >= 10 -> trimmed.substring(0, 10)
        trimmed.isEmpty() -> "—"
        else -> trimmed
    }
}

private fun paymentMethodLabel(method: String): String = when (method.lowercase()) {
    "sinpe" -> "SINPE"
    "transfer" -> "Transferencia"
    "cash" -> "Efectivo"
    "card" -> "Tarjeta"
    else -> "Otro"
}

private fun invoiceStatusLabel(status: String): String = when (status.lowercase()) {
    "paid" -> "Pagada"
    "partial" -> "Abonada"
    "overdue" -> "Vencida"
    "draft" -> "Borrador"
    "cancelled" -> "Cancelada"
    else -> "Pendiente"
}

@Composable
fun DashboardSectionCard(
    title: String,
    iconRes: Int,
    iconTint: Color,
    count: Int,
    emptyText: String,
    isEmpty: Boolean,
    content: @Composable () -> Unit,
) {
    val colors = BodoqueTheme.colors
    BodoqueCard {
        Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Row(
                    modifier = Modifier.weight(1f),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Box(
                        modifier = Modifier
                            .size(34.dp)
                            .clip(RoundedCornerShape(12.dp))
                            .background(iconTint.copy(alpha = 0.14f)),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(
                            painter = painterResource(iconRes),
                            contentDescription = null,
                            tint = iconTint,
                            modifier = Modifier.size(16.dp),
                        )
                    }
                    Text(
                        text = title,
                        style = MaterialTheme.typography.titleSmall,
                        fontWeight = FontWeight.SemiBold,
                        color = colors.titleForeground,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }

                Box(
                    modifier = Modifier
                        .clip(RoundedCornerShape(999.dp))
                        .background(colors.border.copy(alpha = if (colors.isDark) 0.45f else 0.35f))
                        .padding(horizontal = 8.dp, vertical = 2.dp),
                ) {
                    Text(
                        text = count.toString(),
                        style = MaterialTheme.typography.labelSmall,
                        color = colors.mutedForeground,
                    )
                }
            }

            HorizontalDivider(color = colors.border.copy(alpha = 0.45f))

            if (isEmpty) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(vertical = 22.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = emptyText,
                        style = MaterialTheme.typography.bodySmall,
                        color = colors.mutedForeground,
                    )
                }
            } else {
                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    content()
                }
            }
        }
    }
}

@Composable
fun DashboardPurchasesCard(
    title: String,
    iconRes: Int,
    iconTint: Color,
    items: List<DashboardPurchaseItem>,
    completedMode: Boolean,
    emptyText: String,
    onOpenCustomer: (String) -> Unit,
) {
    val colors = BodoqueTheme.colors
    DashboardSectionCard(
        title = title,
        iconRes = iconRes,
        iconTint = iconTint,
        count = items.size,
        emptyText = emptyText,
        isEmpty = items.isEmpty(),
    ) {
        items.forEach { item ->
            val heading = if (item.quantity > 1) "${item.quantity} × ${item.description}" else item.description
            val dateText = if (completedMode) {
                item.deliveredAt?.let(::shortDate) ?: shortDate(item.purchasedAt)
            } else {
                shortDate(item.purchasedAt)
            }
            val (payLabel, payColor) = when (item.paymentStatus) {
                "paid" -> "Pagado" to colors.success
                "partial" -> "Abonado" to colors.accent
                else -> "Debe" to colors.warning
            }

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(14.dp))
                    .clickable { onOpenCustomer(item.customerId) }
                    .padding(horizontal = 8.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Column(
                    modifier = Modifier
                        .weight(1f)
                        .padding(end = 10.dp),
                    verticalArrangement = Arrangement.spacedBy(2.dp),
                ) {
                    Text(
                        text = heading,
                        style = MaterialTheme.typography.bodyMedium,
                        fontWeight = FontWeight.Medium,
                        color = colors.titleForeground,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Text(
                        text = "${item.customerName} · $dateText",
                        style = MaterialTheme.typography.bodySmall,
                        color = colors.mutedForeground,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }

                Column(
                    horizontalAlignment = Alignment.End,
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    Text(
                        text = formatColones(item.lineTotal),
                        style = MaterialTheme.typography.bodyMedium,
                        fontWeight = FontWeight.SemiBold,
                        color = colors.titleForeground,
                    )
                    Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                        if (completedMode) {
                            StatusPill(label = "Entregado", color = colors.success)
                        }
                        if (!completedMode || item.paymentStatus != "paid") {
                            StatusPill(label = payLabel, color = payColor)
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun DashboardInvoicesCard(
    invoices: List<DashboardInvoiceItem>,
    onOpenCustomer: (String) -> Unit,
) {
    val colors = BodoqueTheme.colors
    DashboardSectionCard(
        title = "Últimas 5 facturas generadas",
        iconRes = R.drawable.ic_file_text,
        iconTint = colors.warning,
        count = invoices.size,
        emptyText = "Sin facturas generadas",
        isEmpty = invoices.isEmpty(),
    ) {
        invoices.forEach { inv ->
            val statusColor = when (inv.status) {
                "paid" -> colors.success
                "partial" -> colors.accent
                "overdue", "cancelled" -> colors.danger
                else -> colors.warning
            }
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(14.dp))
                    .clickable { onOpenCustomer(inv.customerId) }
                    .padding(horizontal = 8.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Column(
                    modifier = Modifier
                        .weight(1f)
                        .padding(end = 10.dp),
                    verticalArrangement = Arrangement.spacedBy(3.dp),
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        Text(
                            text = "Factura #${inv.invoiceNumber}",
                            style = MaterialTheme.typography.bodyMedium,
                            fontWeight = FontWeight.Medium,
                            color = colors.titleForeground,
                        )
                        StatusPill(label = invoiceStatusLabel(inv.status), color = statusColor)
                    }
                    Text(
                        text = "${inv.customerName} · ${shortDate(inv.issueDate)}",
                        style = MaterialTheme.typography.bodySmall,
                        color = colors.mutedForeground,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }

                Column(
                    horizontalAlignment = Alignment.End,
                    verticalArrangement = Arrangement.spacedBy(2.dp),
                ) {
                    Text(
                        text = formatColones(inv.total),
                        style = MaterialTheme.typography.bodyMedium,
                        fontWeight = FontWeight.SemiBold,
                        color = colors.titleForeground,
                    )
                    if (isPositiveAmount(inv.remainingAmount)) {
                        Text(
                            text = "Debe ${formatColones(inv.remainingAmount)}",
                            style = MaterialTheme.typography.labelSmall,
                            color = colors.warning,
                        )
                    }
                }
            }
        }
    }
}

@Composable
fun DashboardPaymentsCard(
    payments: List<DashboardPaymentItem>,
    onOpenCustomer: (String) -> Unit,
) {
    val colors = BodoqueTheme.colors
    DashboardSectionCard(
        title = "Últimos 5 abonos",
        iconRes = R.drawable.ic_hand_coins,
        iconTint = colors.success,
        count = payments.size,
        emptyText = "Sin abonos registrados",
        isEmpty = payments.isEmpty(),
    ) {
        payments.forEach { payment ->
            val customerId = payment.customerId.orEmpty()
            val canOpen = customerId.isNotBlank()
            val context = when {
                payment.invoiceNumber != null -> "Factura #${payment.invoiceNumber}"
                !payment.itemDescription.isNullOrBlank() -> payment.itemDescription
                !payment.notes.isNullOrBlank() -> payment.notes
                else -> "Abono"
            }

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(14.dp))
                    .then(
                        if (canOpen) {
                            Modifier.clickable { onOpenCustomer(customerId) }
                        } else {
                            Modifier
                        },
                    )
                    .padding(horizontal = 8.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Column(
                    modifier = Modifier
                        .weight(1f)
                        .padding(end = 10.dp),
                    verticalArrangement = Arrangement.spacedBy(3.dp),
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        Text(
                            text = payment.customerName,
                            style = MaterialTheme.typography.bodyMedium,
                            fontWeight = FontWeight.Medium,
                            color = colors.titleForeground,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f, fill = false),
                        )
                        StatusPill(label = paymentMethodLabel(payment.method), color = colors.accent)
                    }
                    Text(
                        text = "$context · ${shortDate(payment.paidAt)}",
                        style = MaterialTheme.typography.bodySmall,
                        color = colors.mutedForeground,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }

                Text(
                    text = "+${formatColones(payment.amount)}",
                    style = MaterialTheme.typography.bodyMedium,
                    fontWeight = FontWeight.SemiBold,
                    color = colors.success,
                )
            }
        }
    }
}

@Composable
fun DashboardSkeletonCard() {
    BodoqueCard {
        Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                BodoqueSkeletonBar(modifier = Modifier.size(34.dp), height = 34.dp, cornerRadius = 12.dp)
                BodoqueSkeletonBar(modifier = Modifier.fillMaxWidth(0.55f), height = 16.dp)
            }
            repeat(5) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(
                        modifier = Modifier.weight(1f),
                        verticalArrangement = Arrangement.spacedBy(5.dp),
                    ) {
                        BodoqueSkeletonBar(modifier = Modifier.fillMaxWidth(0.68f), height = 13.dp)
                        BodoqueSkeletonBar(modifier = Modifier.fillMaxWidth(0.45f), height = 10.dp)
                    }
                    BodoqueSkeletonBar(
                        modifier = Modifier
                            .padding(start = 12.dp)
                            .height(18.dp)
                            .fillMaxWidth(0.22f),
                        height = 18.dp,
                        cornerRadius = 8.dp,
                    )
                }
            }
        }
    }
}

@Composable
private fun StatusPill(label: String, color: Color) {
    Box(
        modifier = Modifier
            .clip(RoundedCornerShape(999.dp))
            .background(color.copy(alpha = 0.14f))
            .padding(horizontal = 7.dp, vertical = 2.dp),
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.labelSmall,
            fontWeight = FontWeight.Medium,
            color = color,
        )
    }
}
