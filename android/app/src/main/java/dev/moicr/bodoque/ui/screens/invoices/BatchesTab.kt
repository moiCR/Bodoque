package dev.moicr.bodoque.ui.screens.invoices

import android.content.Context
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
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
import dev.moicr.bodoque.data.api.GlobalInvoiceBatch
import dev.moicr.bodoque.ui.components.ActionMenuEntry
import dev.moicr.bodoque.ui.components.BodoqueActionMenu
import dev.moicr.bodoque.ui.components.BodoqueBadge
import dev.moicr.bodoque.ui.components.BodoqueCard
import dev.moicr.bodoque.ui.components.BodoqueCardSkeletonList
import dev.moicr.bodoque.ui.components.BodoquePrimaryButton
import dev.moicr.bodoque.ui.components.formatColones
import dev.moicr.bodoque.ui.components.isPositiveAmount
import dev.moicr.bodoque.ui.theme.BodoqueTheme

@Composable
fun BatchesTab(
    batches: List<GlobalInvoiceBatch>,
    loading: Boolean,
    error: String?,
    hasQuery: Boolean,
    busyBatchId: String?,
    onClearSearch: () -> Unit,
    onRetry: () -> Unit,
    onOpenGenerate: () -> Unit,
    onDownloadPdf: (GlobalInvoiceBatch) -> Unit,
    onPrintPdf: (Context, GlobalInvoiceBatch) -> Unit,
    onSharePdf: (Context, GlobalInvoiceBatch) -> Unit,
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
        if (loading && batches.isEmpty()) {
            item {
                BodoqueCardSkeletonList(count = 3)
            }
        } else if (error != null && batches.isEmpty()) {
            item {
                BodoqueCard {
                    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Text(
                            text = "Error cargando cortes",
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
        } else if (batches.isEmpty()) {
            item {
                BodoqueCard {
                    Column(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Text(
                            text = if (hasQuery) "Sin cortes que coincidan" else "Aún no hay cortes globales",
                            style = MaterialTheme.typography.titleMedium,
                            color = colors.titleForeground,
                        )
                        Text(
                            text = if (hasQuery) {
                                "Prueba otro término o limpia la búsqueda."
                            } else {
                                "Genera un corte con el botón + para agrupar facturas 2×2."
                            },
                            style = MaterialTheme.typography.bodySmall,
                            color = colors.mutedForeground,
                        )
                        Spacer(modifier = Modifier.height(4.dp))
                        BodoquePrimaryButton(
                            text = if (hasQuery) "Limpiar búsqueda" else "Nuevo corte 2×2",
                            onClick = { if (hasQuery) onClearSearch() else onOpenGenerate() },
                        )
                    }
                }
            }
        } else {
            items(
                items = batches,
                key = { it.id },
            ) { batch ->
                BatchCard(
                    batch = batch,
                    isBusy = busyBatchId == batch.id,
                    onDownloadPdf = { onDownloadPdf(batch) },
                    onPrintPdf = { onPrintPdf(context, batch) },
                    onSharePdf = { onSharePdf(context, batch) },
                )
            }
        }
    }
}

@Composable
private fun BatchCard(
    batch: GlobalInvoiceBatch,
    isBusy: Boolean,
    onDownloadPdf: () -> Unit,
    onPrintPdf: () -> Unit,
    onSharePdf: () -> Unit,
) {
    val colors = BodoqueTheme.colors
    val hasRemaining = isPositiveAmount(batch.remainingAmount)
    val (statusLabel, statusColor) = when {
        !hasRemaining && batch.invoicesCount > 0 -> "Cobrado" to colors.success
        isPositiveAmount(batch.paidAmount) -> "En cobro" to colors.accent
        else -> "Pendiente" to colors.warning
    }

    val dateLine = when {
        batch.startDate != null && (batch.defaultIssueDate ?: batch.endDate) != null &&
            batch.startDate != (batch.defaultIssueDate ?: batch.endDate) ->
            "Período ${batch.startDate} → ${batch.defaultIssueDate ?: batch.endDate}"
        (batch.defaultIssueDate ?: batch.endDate) != null ->
            "Emisión ${batch.defaultIssueDate ?: batch.endDate}"
        else -> "Sin fecha de emisión"
    }

    val menuItems = listOf(
        ActionMenuEntry(
            label = "Descargar PDF 2×2",
            iconRes = R.drawable.ic_download,
            onClick = onDownloadPdf,
        ),
        ActionMenuEntry(
            label = "Imprimir lote",
            iconRes = R.drawable.ic_printer,
            onClick = onPrintPdf,
        ),
        ActionMenuEntry(
            label = "Compartir PDF",
            iconRes = R.drawable.ic_share,
            onClick = onSharePdf,
        ),
    )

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
                            text = batch.name,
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
                        text = dateLine,
                        style = MaterialTheme.typography.bodySmall,
                        color = colors.mutedForeground,
                    )
                }
                BodoqueActionMenu(items = menuItems, busy = isBusy)
            }

            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(14.dp))
                    .background(colors.muted.copy(alpha = 0.72f))
                    .padding(horizontal = 12.dp, vertical = 10.dp),
                verticalArrangement = Arrangement.spacedBy(3.dp),
            ) {
                Text(
                    text = "${batch.invoicesCount} clientes · ${batch.itemsCount} productos",
                    style = MaterialTheme.typography.labelMedium,
                    color = colors.titleForeground,
                )
                Text(
                    text = "${batch.paidCount} pagadas · ${batch.partialCount} abonadas · ${batch.pendingCount} pendientes",
                    style = MaterialTheme.typography.bodySmall,
                    color = colors.mutedForeground,
                )
            }

            HorizontalDivider(color = colors.border.copy(alpha = 0.55f))

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                BatchMoneyCell("Total", formatColones(batch.totalAmount), colors.titleForeground)
                BatchMoneyCell("Cobrado", formatColones(batch.paidAmount), colors.success)
                BatchMoneyCell(
                    "Debe",
                    formatColones(batch.remainingAmount),
                    if (hasRemaining) colors.warning else colors.mutedForeground,
                )
            }
        }
    }
}

@Composable
private fun BatchMoneyCell(label: String, value: String, valueColor: Color) {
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
