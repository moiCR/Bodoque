package dev.moicr.bodoque.ui.screens.invoices

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.moicr.bodoque.R
import dev.moicr.bodoque.ui.components.BodoqueBadge
import dev.moicr.bodoque.ui.components.BodoqueIconButton
import dev.moicr.bodoque.ui.components.BodoqueModalSheet
import dev.moicr.bodoque.ui.components.BodoquePrimaryButton
import dev.moicr.bodoque.ui.components.BodoqueSecondaryButton
import dev.moicr.bodoque.ui.components.IntegratedField
import dev.moicr.bodoque.ui.components.IntegratedSearchBar
import dev.moicr.bodoque.ui.components.formatColones
import dev.moicr.bodoque.ui.theme.BodoqueTheme

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun InvoicesScreen(
    viewModel: InvoicesViewModel,
    onOpenCustomer: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = BodoqueTheme.colors
    val globalState by viewModel.globalState.collectAsStateWithLifecycle()
    val filteredBatches = viewModel.filteredBatches()
    val filteredInvoices = viewModel.filteredInvoices()
    val hasQuery = viewModel.searchQuery.isNotBlank()

    Column(
        modifier = modifier
            .fillMaxSize()
            .background(colors.background)
            .statusBarsPadding(),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 18.dp, vertical = 14.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = "Facturas",
                        style = MaterialTheme.typography.headlineMedium,
                        color = colors.titleForeground,
                    )
                    val summary = globalState.summary
                    val subtitle = "${summary.totalBatches} cortes · ${summary.totalInvoices} facturas · Pendiente ${
                        formatColones(summary.remainingAmount)
                    }"
                    Text(
                        text = subtitle,
                        style = MaterialTheme.typography.bodySmall,
                        color = colors.mutedForeground,
                    )
                }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    BodoqueIconButton(
                        iconRes = R.drawable.ic_rotate_ccw,
                        contentDescription = "Actualizar facturas",
                        onClick = viewModel::refresh,
                        enabled = !viewModel.loading && !viewModel.refreshing,
                    )
                    BodoqueIconButton(
                        iconRes = R.drawable.ic_plus,
                        contentDescription = "Generar corte global",
                        onClick = viewModel::openGenerateBatch,
                        primary = true,
                    )
                }
            }

            IntegratedSearchBar(
                query = viewModel.searchQuery,
                onQueryChange = viewModel::onQueryChange,
                placeholder = "Buscar por lote, cliente, #factura o producto...",
                modifier = Modifier.fillMaxWidth(),
            )

            Row(
                modifier = Modifier
                    .clip(RoundedCornerShape(18.dp))
                    .background(colors.secondary.copy(alpha = if (colors.isDark) 0.78f else 0.95f))
                    .border(1.dp, colors.border, RoundedCornerShape(18.dp))
                    .padding(4.dp),
                horizontalArrangement = Arrangement.spacedBy(4.dp),
            ) {
                FacturasTab.entries.forEach { tab ->
                    val selected = tab == viewModel.activeTab
                    val count = when (tab) {
                        FacturasTab.Batches -> globalState.batches.size
                        FacturasTab.AllInvoices -> globalState.invoices.size
                    }
                    val pillShape = RoundedCornerShape(14.dp)
                    Row(
                        modifier = Modifier
                            .weight(1f)
                            .clip(pillShape)
                            .background(if (selected) colors.primary else colors.secondary.copy(alpha = 0f))
                            .clickable { viewModel.selectTab(tab) }
                            .padding(horizontal = 12.dp, vertical = 9.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.Center,
                    ) {
                        Text(
                            text = tab.label,
                            style = MaterialTheme.typography.labelMedium.copy(
                                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
                            ),
                            color = if (selected) colors.primaryForeground else colors.mutedForeground,
                            maxLines = 1,
                        )
                        if (count > 0) {
                            Box(modifier = Modifier.padding(start = 6.dp)) {
                                BodoqueBadge(
                                    text = count.toString(),
                                    textColor = if (selected) colors.primaryForeground else colors.mutedForeground,
                                    backgroundColor = if (selected) {
                                        colors.primaryForeground.copy(alpha = 0.16f)
                                    } else {
                                        colors.muted
                                    },
                                )
                            }
                        }
                    }
                }
            }
        }

        PullToRefreshBox(
            isRefreshing = viewModel.refreshing,
            onRefresh = viewModel::refresh,
            modifier = Modifier
                .fillMaxWidth()
                .weight(1f),
        ) {
            AnimatedContent(
                targetState = viewModel.activeTab,
                transitionSpec = { fadeIn(tween(170)) togetherWith fadeOut(tween(130)) },
                label = "facturas_tab_content",
            ) { tab ->
                when (tab) {
                    FacturasTab.Batches -> BatchesTab(
                        batches = filteredBatches,
                        loading = viewModel.loading,
                        error = viewModel.error,
                        hasQuery = hasQuery,
                        busyBatchId = viewModel.busyBatchId,
                        onClearSearch = { viewModel.onQueryChange("") },
                        onRetry = viewModel::refresh,
                        onOpenGenerate = viewModel::openGenerateBatch,
                        onDownloadPdf = viewModel::downloadBatchPdf,
                        onPrintPdf = viewModel::printBatchPdf,
                        onSharePdf = viewModel::shareBatchPdf,
                    )
                    FacturasTab.AllInvoices -> AllInvoicesTab(
                        invoices = filteredInvoices,
                        statusFilter = viewModel.statusFilter,
                        loading = viewModel.loading,
                        error = viewModel.error,
                        hasQuery = hasQuery,
                        busyInvoiceId = viewModel.busyInvoiceId,
                        onSelectFilter = viewModel::selectStatusFilter,
                        onRetry = viewModel::refresh,
                        onPayInvoice = viewModel::openPayment,
                        onMarkPaid = viewModel::markInvoicePaid,
                        onDownloadPdf = viewModel::downloadInvoicePdf,
                        onPrintPdf = viewModel::printInvoicePdf,
                        onSharePdf = viewModel::shareInvoicePdf,
                        onOpenCustomer = onOpenCustomer,
                    )
                }
            }
        }
    }

    viewModel.generateForm?.let { form ->
        GenerateBatchSheet(
            form = form,
            onUpdate = viewModel::updateGenerateForm,
            onReloadPreview = viewModel::reloadPreviewForDate,
            onToggleCandidate = viewModel::toggleCandidate,
            onSelectAll = viewModel::selectAllCandidates,
            onSubmit = viewModel::submitGenerateBatch,
            onDismiss = viewModel::closeGenerateForm,
        )
    }

    viewModel.paymentForm?.let { form ->
        GlobalInvoicePaymentSheet(
            form = form,
            onUpdate = viewModel::updatePayment,
            onSubmit = viewModel::submitPayment,
            onDismiss = viewModel::closePayment,
        )
    }
}

@Composable
private fun GlobalInvoicePaymentSheet(
    form: GlobalPaymentFormState,
    onUpdate: ((GlobalPaymentFormState) -> GlobalPaymentFormState) -> Unit,
    onSubmit: () -> Unit,
    onDismiss: () -> Unit,
) {
    val colors = BodoqueTheme.colors
    val methods = listOf("SINPE", "Efectivo", "Transferencia")

    BodoqueModalSheet(
        title = "Registrar abono",
        subtitle = "Factura #${form.invoice.invoiceNumber} · ${form.invoice.customerName} · Pendiente ${
            formatColones(form.invoice.remainingAmount)
        }",
        onDismiss = onDismiss,
        footer = {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                BodoqueSecondaryButton(
                    text = "Cancelar",
                    onClick = onDismiss,
                    enabled = !form.saving,
                    modifier = Modifier.weight(1f),
                )
                BodoquePrimaryButton(
                    text = "Registrar abono",
                    onClick = onSubmit,
                    loading = form.saving,
                    modifier = Modifier.weight(1.3f),
                )
            }
        },
    ) {
        IntegratedField(
            label = "Monto del abono (₡) *",
            value = form.amount,
            onValueChange = { v -> onUpdate { it.copy(amount = v) } },
            enabled = !form.saving,
            keyboardOptions = KeyboardOptions(
                keyboardType = KeyboardType.Decimal,
                imeAction = ImeAction.Next,
            ),
        )

        Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Text(
                text = "Método de pago",
                style = MaterialTheme.typography.labelMedium,
                color = colors.mutedForeground,
            )
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                methods.forEach { method ->
                    val selected = form.method == method
                    val shape = RoundedCornerShape(14.dp)
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .height(42.dp)
                            .clip(shape)
                            .background(if (selected) colors.primary else colors.secondary)
                            .border(
                                1.dp,
                                if (selected) colors.primaryBorder else colors.border,
                                shape,
                            )
                            .clickable(enabled = !form.saving) {
                                onUpdate { it.copy(method = method) }
                            },
                        contentAlignment = Alignment.Center,
                    ) {
                        Text(
                            text = method,
                            style = MaterialTheme.typography.labelMedium,
                            color = if (selected) colors.primaryForeground else colors.foreground,
                        )
                    }
                }
            }
        }

        IntegratedField(
            label = "Referencia",
            value = form.reference,
            onValueChange = { v -> onUpdate { it.copy(reference = v) } },
            placeholder = "Opcional",
            enabled = !form.saving,
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Next),
        )

        IntegratedField(
            label = "Notas",
            value = form.notes,
            onValueChange = { v -> onUpdate { it.copy(notes = v) } },
            placeholder = "Opcional",
            enabled = !form.saving,
            keyboardOptions = KeyboardOptions(
                capitalization = KeyboardCapitalization.Sentences,
                imeAction = ImeAction.Done,
            ),
        )
    }
}
