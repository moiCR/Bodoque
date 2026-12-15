package dev.moicr.bodoque.data.store

import dev.moicr.bodoque.data.api.ApiResult
import dev.moicr.bodoque.data.api.CustomerInvoice
import dev.moicr.bodoque.data.api.GlobalInvoice
import dev.moicr.bodoque.data.api.GlobalInvoiceBatch
import dev.moicr.bodoque.data.api.GlobalInvoicesSummary
import dev.moicr.bodoque.data.api.InvoicesApi
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import java.util.Locale

data class InvoiceGlobalState(
    val batches: List<GlobalInvoiceBatch> = emptyList(),
    val invoices: List<GlobalInvoice> = emptyList(),
    val summary: GlobalInvoicesSummary = GlobalInvoicesSummary(),
    val loaded: Boolean = false,
)

class InvoiceStore(private val invoicesApi: InvoicesApi) {
    private val _state = MutableStateFlow(InvoiceGlobalState())
    val state: StateFlow<InvoiceGlobalState> = _state.asStateFlow()

    suspend fun load(forceRefresh: Boolean = false): ApiResult<InvoiceGlobalState> {
        val current = _state.value
        if (!forceRefresh && current.loaded) {
            return ApiResult.Success(current)
        }

        return when (val res = invoicesApi.fetchGlobalInvoices()) {
            is ApiResult.Success -> {
                val next = InvoiceGlobalState(
                    batches = res.data.batches,
                    invoices = res.data.invoices,
                    summary = res.data.summary,
                    loaded = true,
                )
                _state.value = next
                ApiResult.Success(next)
            }
            is ApiResult.Failure -> res
        }
    }

    fun applyGeneratedBatch(
        batch: GlobalInvoiceBatch,
        generatedInvoices: List<GlobalInvoice>,
    ) {
        _state.update { current ->
            val nextBatches = listOf(batch) + current.batches.filterNot { it.id == batch.id }
            val generatedIds = generatedInvoices.map { it.id }.toSet()
            val nextInvoices = generatedInvoices + current.invoices.filterNot { it.id in generatedIds }
            current.copy(
                batches = nextBatches,
                invoices = nextInvoices,
                summary = recomputeSummary(nextBatches, nextInvoices, current.summary),
                loaded = true,
            )
        }
    }

    fun applyUpdatedInvoice(updated: CustomerInvoice) {
        _state.update { current ->
            val idx = current.invoices.indexOfFirst { it.id == updated.id }
            if (idx < 0) return@update current
            val old = current.invoices[idx]
            val replaced = old.copy(
                status = updated.status,
                paidAmount = updated.paidAmount,
                remainingAmount = updated.remainingAmount,
                items = updated.items,
                payments = updated.payments,
                pdfKey = updated.pdfKey,
            )
            val nextInvoices = current.invoices.toMutableList().apply { set(idx, replaced) }
            val nextBatches = current.batches.map { batch ->
                if (batch.id == replaced.periodId) {
                    recomputeBatchStats(batch, nextInvoices)
                } else {
                    batch
                }
            }
            current.copy(
                batches = nextBatches,
                invoices = nextInvoices,
                summary = recomputeSummary(nextBatches, nextInvoices, current.summary),
            )
        }
    }

    fun clear() {
        _state.value = InvoiceGlobalState()
    }

    private fun recomputeBatchStats(
        batch: GlobalInvoiceBatch,
        invoices: List<GlobalInvoice>,
    ): GlobalInvoiceBatch {
        val members = invoices.filter { it.periodId == batch.id }
        if (members.isEmpty()) return batch
        var paidCount = 0
        var partialCount = 0
        var pendingCount = 0
        var totalAmount = 0.0
        var paidAmount = 0.0
        var remainingAmount = 0.0
        for (inv in members) {
            when (inv.status) {
                "paid" -> paidCount += 1
                "partial" -> partialCount += 1
                "cancelled" -> {}
                else -> pendingCount += 1
            }
            totalAmount += inv.total.toDoubleOrNull() ?: 0.0
            paidAmount += inv.paidAmount.toDoubleOrNull() ?: 0.0
            remainingAmount += inv.remainingAmount.toDoubleOrNull() ?: 0.0
        }
        return batch.copy(
            invoicesCount = members.size,
            paidCount = paidCount,
            partialCount = partialCount,
            pendingCount = pendingCount,
            totalAmount = String.format(Locale.US, "%.2f", totalAmount),
            paidAmount = String.format(Locale.US, "%.2f", paidAmount),
            remainingAmount = String.format(Locale.US, "%.2f", remainingAmount),
        )
    }

    private fun recomputeSummary(
        batches: List<GlobalInvoiceBatch>,
        invoices: List<GlobalInvoice>,
        previous: GlobalInvoicesSummary,
    ): GlobalInvoicesSummary {
        var paidCount = 0
        var partialCount = 0
        var pendingCount = 0
        var totalAmount = 0.0
        var paidAmount = 0.0
        var remainingAmount = 0.0
        for (inv in invoices) {
            when (inv.status) {
                "paid" -> paidCount += 1
                "partial" -> partialCount += 1
                "cancelled" -> {}
                else -> pendingCount += 1
            }
            totalAmount += inv.total.toDoubleOrNull() ?: 0.0
            paidAmount += inv.paidAmount.toDoubleOrNull() ?: 0.0
            remainingAmount += inv.remainingAmount.toDoubleOrNull() ?: 0.0
        }
        return previous.copy(
            totalBatches = batches.size,
            totalInvoices = invoices.size,
            paidCount = paidCount,
            partialCount = partialCount,
            pendingCount = pendingCount,
            totalAmount = String.format(Locale.US, "%.2f", totalAmount),
            paidAmount = String.format(Locale.US, "%.2f", paidAmount),
            remainingAmount = String.format(Locale.US, "%.2f", remainingAmount),
        )
    }
}
