package dev.moicr.bodoque.ui.screens.invoices

import android.content.Context
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import dev.moicr.bodoque.R
import dev.moicr.bodoque.data.api.GlobalInvoice
import dev.moicr.bodoque.ui.components.ActionMenuEntry
import dev.moicr.bodoque.ui.components.BodoqueActionMenu
import dev.moicr.bodoque.ui.components.BodoqueBadge
import dev.moicr.bodoque.ui.components.BodoqueCard
import dev.moicr.bodoque.ui.components.BodoqueCardSkeletonList
import dev.moicr.bodoque.ui.components.BodoquePrimaryButton
import dev.moicr.bodoque.ui.components.formatColones
import dev.moicr.bodoque.ui.components.isPositiveAmount
import dev.moicr.bodoque.ui.theme.BodoqueTheme

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun AllInvoicesTab(
    invoices: List<GlobalInvoice>,
    statusFilter: InvoiceStatusFilter,
    loading: Boolean,
    error: String?,
    hasQuery: Boolean,
    busyInvoiceId: String?,
    onSelectFilter: (InvoiceStatusFilter) -> Unit,
    onRetry: () -> Unit,
    onPayInvoice: (GlobalInvoice) -> Unit,
    onMarkPaid: (GlobalInvoice) -> Unit,
    onDownloadPdf: (GlobalInvoice) -> Unit,
    onPrintPdf: (Context, GlobalInvoice) -> Unit,
    onSharePdf: (Context, GlobalInvoice) -> Unit,
    onOpenCustomer: (String) -> Unit,
) {
    val colors = BodoqueTheme.colors
    val context = LocalContext.current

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
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                InvoiceStatusFilter.entries.forEach { filter ->
                    val selected = filter == statusFilter
                    val shape = RoundedCornerShape(999.dp)
                    Box(
                        modifier = Modifier
                            .clip(shape)
                            .background(if (selected) colors.primary else colors.secondary)
                            .border(
                                1.dp,
                                if (selected) colors.primaryBorder else colors.border,
                                shape,
                            )
                            .clickable { onSelectFilter(filter) }
                            .padding(horizontal = 13.dp, vertical = 7.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        Text(
                            text = filter.label,
                            style = MaterialTheme.typography.labelMedium,
                            color = if (selected) colors.primaryForeground else colors.mutedForeground,
                        )
                    }
                }
            }
        }

        if (loading && invoices.isEmpty()) {
            item {
                BodoqueCardSkeletonList(count = 3)
            }
        } else if (error != null && invoices.isEmpty()) {
            item {
                BodoqueCard {
                    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Text(
                            text = "Error cargando facturas",
                            style = MaterialTheme.typography.titleMedium,
                            color = colors.danger,
                        )
                        Text(
                            text = error,
                            style = MaterialTheme.typography.bodySmall,
                            color = colors.mutedForeground,
                        )
                        BodoquePrimaryButton(
                            text = "Reintentar",
                            onClick = onRetry,
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                }
            }
        } else if (invoices.isEmpty()) {
            item {
                BodoqueCard {
                    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        Text(
                            text = if (hasQuery) "Sin facturas que coincidan" else "Sin facturas en esta vista",
                            style = MaterialTheme.typography.titleMedium,
                            color = colors.titleForeground,
                        )
                        Text(
                            text = if (hasQuery) {
                                "Prueba otro término de búsqueda o cambia el filtro."
                            } else {
                                "Genera un corte global con el botón + para emitir facturas a todos los clientes pendientes."
                            },
                            style = MaterialTheme.typography.bodySmall,
                            color = colors.mutedForeground,
                        )
                    }
                }
            }
        } else {
            items(
                items = invoices,
                key = { it.id },
            ) { invoice ->
                GlobalInvoiceCard(
                    invoice = invoice,
                    isBusy = busyInvoiceId == invoice.id,
                    onPay = { onPayInvoice(invoice) },
                    onMarkPaid = { onMarkPaid(invoice) },
                    onDownloadPdf = { onDownloadPdf(invoice) },
                    onPrintPdf = { onPrintPdf(context, invoice) },
                    onSharePdf = { onSharePdf(context, invoice) },
                    onOpenCustomer = { onOpenCustomer(invoice.customerId) },
                )
            }
        }
    }
}

@Composable
private fun GlobalInvoiceCard(
    invoice: GlobalInvoice,
    isBusy: Boolean,
    onPay: () -> Unit,
    onMarkPaid: () -> Unit,
    onDownloadPdf: () -> Unit,
    onPrintPdf: () -> Unit,
    onSharePdf: () -> Unit,
    onOpenCustomer: () -> Unit,
) {
    val colors = BodoqueTheme.colors
    val hasRemaining = isPositiveAmount(invoice.remainingAmount) && invoice.status != "cancelled"
    val (statusLabel, statusColor) = when (invoice.status) {
        "paid" -> "Pagada" to colors.success
        "partial" -> "Abonada" to colors.accent
        "overdue" -> "Vencida" to colors.danger
        "cancelled" -> "Cancelada" to colors.mutedForeground
        else -> "Pendiente" to colors.warning
    }

    val metaLine = if (invoice.periodName != null) {
        "${invoice.periodName} · ${invoice.issueDate} · ${invoice.itemsCount} productos"
    } else {
        "Emitida ${invoice.issueDate} · Vence ${invoice.dueDate} · ${invoice.itemsCount} productos"
    }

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
                    label = "Marcar pagada",
                    iconRes = R.drawable.ic_check,
                    onClick = onMarkPaid,
                ),
            )
        }
        add(
            ActionMenuEntry(
                label = "Descargar PDF",
                iconRes = R.drawable.ic_download,
                onClick = onDownloadPdf,
            ),
        )
        add(
            ActionMenuEntry(
                label = "Imprimir",
                iconRes = R.drawable.ic_printer,
                onClick = onPrintPdf,
            ),
        )
        add(
            ActionMenuEntry(
                label = "Compartir PDF",
                iconRes = R.drawable.ic_share,
                onClick = onSharePdf,
            ),
        )
        add(
            ActionMenuEntry(
                label = "Ver cliente",
                iconRes = R.drawable.ic_user,
                onClick = onOpenCustomer,
            ),
        )
    }

    BodoqueCard(onClick = onOpenCustomer) {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.Top,
            ) {
                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(3.dp),
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Text(
                            text = "Factura #${invoice.invoiceNumber}",
                            style = MaterialTheme.typography.titleMedium,
                            color = colors.titleForeground,
                        )
                        BodoqueBadge(
                            text = statusLabel,
                            textColor = statusColor,
                            backgroundColor = statusColor.copy(alpha = 0.14f),
                        )
                    }
                    Text(
                        text = invoice.customerName,
                        style = MaterialTheme.typography.titleSmall,
                        color = colors.accent,
                    )
                    Text(
                        text = metaLine,
                        style = MaterialTheme.typography.bodySmall,
                        color = colors.mutedForeground,
                    )
                }
                BodoqueActionMenu(items = menuItems, busy = isBusy)
            }

            if (invoice.items.isNotEmpty()) {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(14.dp))
                        .background(colors.muted.copy(alpha = 0.7f))
                        .padding(horizontal = 12.dp, vertical = 10.dp),
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    invoice.items.take(3).forEach { item ->
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Text(
                                text = "${item.quantity}× ${item.description}",
                                style = MaterialTheme.typography.bodySmall,
                                color = colors.foreground,
                                modifier = Modifier.weight(1f),
                            )
                            Text(
                                text = formatColones(item.lineTotal),
                                style = MaterialTheme.typography.bodySmall,
                                color = colors.mutedForeground,
                            )
                        }
                    }
                    if (invoice.items.size > 3) {
                        Text(
                            text = "+${invoice.items.size - 3} producto(s) más",
                            style = MaterialTheme.typography.labelSmall,
                            color = colors.mutedForeground,
                        )
                    }
                }
            }

            HorizontalDivider(color = colors.border.copy(alpha = 0.55f))

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                GlobalMoneyCell("Total", formatColones(invoice.total), colors.titleForeground)
                GlobalMoneyCell("Pagado", formatColones(invoice.paidAmount), colors.success)
                GlobalMoneyCell(
                    "Debe",
                    formatColones(invoice.remainingAmount),
                    if (hasRemaining) colors.warning else colors.mutedForeground,
                )
            }
        }
    }
}

@Composable
private fun GlobalMoneyCell(label: String, value: String, valueColor: Color) {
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
