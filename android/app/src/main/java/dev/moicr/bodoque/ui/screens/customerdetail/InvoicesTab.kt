package dev.moicr.bodoque.ui.screens.customerdetail

import android.content.Context
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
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
import dev.moicr.bodoque.data.api.CustomerInvoice
import dev.moicr.bodoque.data.store.CachedCustomerDetail
import dev.moicr.bodoque.ui.components.ActionMenuEntry
import dev.moicr.bodoque.ui.components.BodoqueActionMenu
import dev.moicr.bodoque.ui.components.BodoqueBadge
import dev.moicr.bodoque.ui.components.BodoqueCard
import dev.moicr.bodoque.ui.components.BodoqueIconButton
import dev.moicr.bodoque.ui.components.formatColones
import dev.moicr.bodoque.ui.components.isPositiveAmount
import dev.moicr.bodoque.ui.theme.BodoqueTheme

@Composable
fun InvoicesTab(
    detail: CachedCustomerDetail,
    busyInvoiceId: String?,
    onGenerateInvoice: () -> Unit,
    onPayInvoice: (CustomerInvoice) -> Unit,
    onMarkPaid: (CustomerInvoice) -> Unit,
    onDownloadPdf: (CustomerInvoice) -> Unit,
    onPrintPdf: (Context, CustomerInvoice) -> Unit,
    onSharePdf: (Context, CustomerInvoice) -> Unit,
) {
    val colors = BodoqueTheme.colors
    val context = LocalContext.current
    val invoices = detail.invoices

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
                val summary = detail.invoiceSummary
                val info = "${invoices.size} facturas · ${summary.uninvoicedCount} sin facturar (${formatColones(summary.uninvoicedTotal)})"
                Text(
                    text = info,
                    style = MaterialTheme.typography.bodySmall,
                    color = colors.mutedForeground,
                    modifier = Modifier.weight(1f),
                )
                BodoqueIconButton(
                    iconRes = R.drawable.ic_plus,
                    contentDescription = "Generar factura individual",
                    onClick = onGenerateInvoice,
                    primary = true,
                    enabled = summary.uninvoicedCount > 0L,
                    size = 38.dp,
                    iconSize = 16.dp,
                )
            }
        }

        if (invoices.isEmpty()) {
            item {
                BodoqueCard {
                    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        Text(
                            text = "Sin facturas generadas",
                            style = MaterialTheme.typography.titleMedium,
                            color = colors.titleForeground,
                        )
                        Text(
                            text = "Cuando generes un corte global o una factura individual con compras pendientes, aparecerán aquí.",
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
                CustomerInvoiceCard(
                    invoice = invoice,
                    isBusy = busyInvoiceId == invoice.id,
                    onPay = { onPayInvoice(invoice) },
                    onMarkPaid = { onMarkPaid(invoice) },
                    onDownloadPdf = { onDownloadPdf(invoice) },
                    onPrintPdf = { onPrintPdf(context, invoice) },
                    onSharePdf = { onSharePdf(context, invoice) },
                )
            }
        }
    }
}

@Composable
private fun CustomerInvoiceCard(
    invoice: CustomerInvoice,
    isBusy: Boolean,
    onPay: () -> Unit,
    onMarkPaid: () -> Unit,
    onDownloadPdf: () -> Unit,
    onPrintPdf: () -> Unit,
    onSharePdf: () -> Unit,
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
                    verticalArrangement = Arrangement.spacedBy(4.dp),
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
                        text = "Emitida ${invoice.issueDate} · Vence ${invoice.dueDate} · ${invoice.itemsCount} productos",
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
                InvoiceMoneyCell("Total", formatColones(invoice.total), colors.titleForeground)
                InvoiceMoneyCell("Pagado", formatColones(invoice.paidAmount), colors.success)
                InvoiceMoneyCell(
                    "Debe",
                    formatColones(invoice.remainingAmount),
                    if (hasRemaining) colors.warning else colors.mutedForeground,
                )
            }
        }
    }
}

@Composable
private fun InvoiceMoneyCell(label: String, value: String, valueColor: Color) {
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
