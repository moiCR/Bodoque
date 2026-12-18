package dev.moicr.bodoque.ui.screens.invoices

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.moicr.bodoque.AppContainer
import dev.moicr.bodoque.data.api.ApiResult
import dev.moicr.bodoque.data.api.GenerateGlobalBatchPayload
import dev.moicr.bodoque.data.api.GlobalInvoice
import dev.moicr.bodoque.data.api.GlobalInvoiceBatch
import dev.moicr.bodoque.data.api.GlobalPreviewCustomer
import dev.moicr.bodoque.data.api.InvoicesApi
import dev.moicr.bodoque.data.api.RecordPaymentPayload
import dev.moicr.bodoque.data.store.InvoiceGlobalState
import dev.moicr.bodoque.data.store.NotificationType
import dev.moicr.bodoque.ui.components.addDaysIso
import dev.moicr.bodoque.ui.components.formatColones
import dev.moicr.bodoque.ui.components.formatMoneyInputInitial
import dev.moicr.bodoque.ui.components.parsePositiveMoney
import dev.moicr.bodoque.ui.components.todayIsoDate
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

enum class FacturasTab(val label: String) {
    Batches("Cortes 2×2"),
    AllInvoices("Todas las facturas"),
}

enum class InvoiceStatusFilter(val label: String) {
    All("Todas"),
    Pending("Pendientes"),
    Partial("Abonadas"),
    Paid("Pagadas"),
}

data class GenerateBatchFormState(
    val loadingPreview: Boolean = true,
    val previewError: String? = null,
    val name: String = "",
    val issueDate: String = todayIsoDate(),
    val dueDate: String = addDaysIso(todayIsoDate(), 7),
    val notes: String = "",
    val candidates: List<GlobalPreviewCustomer> = emptyList(),
    val selectedCustomerIds: Set<String> = emptySet(),
    val saving: Boolean = false,
)

data class GlobalPaymentFormState(
    val invoice: GlobalInvoice,
    val amount: String,
    val method: String = "SINPE",
    val reference: String = "",
    val notes: String = "",
    val saving: Boolean = false,
)

class InvoicesViewModel(
    private val container: AppContainer,
) : ViewModel() {

    val globalState: StateFlow<InvoiceGlobalState> =
        container.invoiceStore.state.stateIn(
            scope = viewModelScope,
            started = SharingStarted.Eagerly,
            initialValue = container.invoiceStore.state.value,
        )

    var activeTab by mutableStateOf(FacturasTab.Batches)
        private set
    var statusFilter by mutableStateOf(InvoiceStatusFilter.All)
        private set
    var searchQuery by mutableStateOf("")
        private set
    var loading by mutableStateOf(false)
        private set
    var refreshing by mutableStateOf(false)
        private set
    var error by mutableStateOf<String?>(null)
        private set

    var busyBatchId by mutableStateOf<String?>(null)
        private set
    var busyInvoiceId by mutableStateOf<String?>(null)
        private set

    var generateForm by mutableStateOf<GenerateBatchFormState?>(null)
        private set
    var paymentForm by mutableStateOf<GlobalPaymentFormState?>(null)
        private set

    init {
        ensureLoaded()
    }

    fun selectTab(tab: FacturasTab) {
        activeTab = tab
    }

    fun selectStatusFilter(filter: InvoiceStatusFilter) {
        statusFilter = filter
    }

    fun onQueryChange(value: String) {
        searchQuery = value
    }

    fun ensureLoaded() {
        if (globalState.value.loaded || loading) return
        fetch(forceRefresh = false, isPull = false)
    }

    fun refresh() {
        fetch(forceRefresh = true, isPull = true)
    }

    private fun fetch(forceRefresh: Boolean, isPull: Boolean) {
        viewModelScope.launch {
            if (isPull) refreshing = true else loading = true
            error = null
            when (val res = container.invoiceStore.load(forceRefresh)) {
                is ApiResult.Success -> error = null
                is ApiResult.Failure -> {
                    error = res.message
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudieron cargar las facturas",
                        res.message,
                    )
                }
            }
            loading = false
            refreshing = false
        }
    }

    fun filteredBatches(): List<GlobalInvoiceBatch> {
        val q = searchQuery.trim().lowercase()
        val batches = globalState.value.batches
        if (q.isEmpty()) return batches
        return batches.filter { b ->
            b.name.lowercase().contains(q) ||
                b.defaultIssueDate.orEmpty().lowercase().contains(q) ||
                b.startDate.orEmpty().lowercase().contains(q) ||
                b.endDate.orEmpty().lowercase().contains(q)
        }
    }

    fun filteredInvoices(): List<GlobalInvoice> {
        val q = searchQuery.trim().lowercase()
        return globalState.value.invoices.filter { inv ->
            val statusMatches = when (statusFilter) {
                InvoiceStatusFilter.All -> true
                InvoiceStatusFilter.Pending -> inv.status == "pending" || inv.status == "overdue"
                InvoiceStatusFilter.Partial -> inv.status == "partial"
                InvoiceStatusFilter.Paid -> inv.status == "paid"
            }
            if (!statusMatches) return@filter false
            if (q.isEmpty()) return@filter true
            inv.customerName.lowercase().contains(q) ||
                "#${inv.invoiceNumber}".contains(q) ||
                inv.invoiceNumber.toString().contains(q) ||
                inv.periodName.orEmpty().lowercase().contains(q) ||
                inv.items.any { it.description.lowercase().contains(q) }
        }
    }

    fun openGenerateBatch() {
        val today = todayIsoDate()
        generateForm = GenerateBatchFormState(
            loadingPreview = true,
            issueDate = today,
            dueDate = addDaysIso(today, 7),
        )
        loadPreview(today)
    }

    fun reloadPreviewForDate() {
        val issueDate = generateForm?.issueDate?.trim().orEmpty().ifEmpty { todayIsoDate() }
        generateForm = generateForm?.copy(loadingPreview = true, previewError = null)
        loadPreview(issueDate)
    }

    private fun loadPreview(issueDate: String) {
        viewModelScope.launch {
            when (val res = container.invoicesApi.previewGlobalInvoices(issueDate)) {
                is ApiResult.Success -> {
                    val preview = res.data
                    generateForm = generateForm?.copy(
                        loadingPreview = false,
                        previewError = null,
                        name = preview.suggestedName,
                        issueDate = preview.issueDate,
                        dueDate = preview.dueDate,
                        candidates = preview.customers,
                        selectedCustomerIds = preview.customers.map { it.customerId }.toSet(),
                    )
                }
                is ApiResult.Failure -> {
                    generateForm = generateForm?.copy(
                        loadingPreview = false,
                        previewError = res.message,
                    )
                }
            }
        }
    }

    fun updateGenerateForm(transform: (GenerateBatchFormState) -> GenerateBatchFormState) {
        generateForm = generateForm?.let(transform)
    }

    fun toggleCandidate(customerId: String) {
        val current = generateForm ?: return
        val next = if (customerId in current.selectedCustomerIds) {
            current.selectedCustomerIds - customerId
        } else {
            current.selectedCustomerIds + customerId
        }
        generateForm = current.copy(selectedCustomerIds = next)
    }

    fun selectAllCandidates(selectAll: Boolean) {
        val current = generateForm ?: return
        val next = if (selectAll) {
            current.candidates.map { it.customerId }.toSet()
        } else {
            emptySet()
        }
        generateForm = current.copy(selectedCustomerIds = next)
    }

    fun closeGenerateForm() {
        if (generateForm?.saving == true) return
        generateForm = null
    }

    fun submitGenerateBatch() {
        val current = generateForm ?: return
        if (current.saving) return
        if (current.selectedCustomerIds.isEmpty()) {
            container.notificationStore.send(
                NotificationType.Warning,
                "Selecciona clientes",
                "Marca al menos un cliente con compras pendientes.",
            )
            return
        }

        val payload = GenerateGlobalBatchPayload(
            name = current.name.trim().takeIf { it.isNotEmpty() },
            issueDate = current.issueDate.trim().ifEmpty { todayIsoDate() },
            dueDate = current.dueDate.trim().ifEmpty { addDaysIso(todayIsoDate(), 7) },
            customerIds = current.selectedCustomerIds.toList(),
            notes = current.notes.trim().takeIf { it.isNotEmpty() },
        )

        generateForm = current.copy(saving = true)
        viewModelScope.launch {
            when (val res = container.invoicesApi.generateGlobalBatch(payload)) {
                is ApiResult.Success -> {
                    val data = res.data
                    container.invoiceStore.applyGeneratedBatch(data.batch, data.invoices)
                    data.invoices.forEach { inv ->
                        container.customerStore.invalidateDetail(inv.customerId)
                    }
                    container.dashboardStore.invalidate()
                    generateForm = null
                    container.notificationStore.send(
                        NotificationType.Success,
                        "Corte generado",
                        "${data.batch.name} · ${data.invoices.size} facturas",
                    )
                }
                is ApiResult.Failure -> {
                    generateForm = generateForm?.copy(saving = false)
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo generar el corte",
                        res.message,
                    )
                }
            }
        }
    }

    fun downloadBatchPdf(batch: GlobalInvoiceBatch) {
        if (busyBatchId != null) return
        busyBatchId = batch.id
        viewModelScope.launch {
            when (val res = container.invoicesApi.downloadBatchPdf(batch.id)) {
                is ApiResult.Success -> {
                    val fileName = InvoicesApi.sanitizeBatchFilename(batch.name)
                    container.pdfHelper.saveToDownloads(fileName, res.data)
                        .onSuccess { path ->
                            container.notificationStore.send(
                                NotificationType.Success,
                                "PDF 2×2 guardado",
                                path,
                            )
                        }
                        .onFailure { err ->
                            container.notificationStore.send(
                                NotificationType.Error,
                                "Error al guardar PDF",
                                err.message.orEmpty(),
                            )
                        }
                }
                is ApiResult.Failure -> {
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo descargar PDF",
                        res.message,
                    )
                }
            }
            busyBatchId = null
        }
    }

    fun printBatchPdf(uiContext: Context, batch: GlobalInvoiceBatch) {
        if (busyBatchId != null) return
        busyBatchId = batch.id
        viewModelScope.launch {
            when (val res = container.invoicesApi.downloadBatchPdf(batch.id)) {
                is ApiResult.Success -> {
                    val fileName = InvoicesApi.sanitizeBatchFilename(batch.name)
                    container.pdfHelper.printPdf(uiContext, batch.name, fileName, res.data)
                        .onFailure { err ->
                            container.notificationStore.send(
                                NotificationType.Error,
                                "Error al imprimir",
                                err.message.orEmpty(),
                            )
                        }
                }
                is ApiResult.Failure -> {
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo obtener el PDF",
                        res.message,
                    )
                }
            }
            busyBatchId = null
        }
    }

    fun shareBatchPdf(uiContext: Context, batch: GlobalInvoiceBatch) {
        if (busyBatchId != null) return
        busyBatchId = batch.id
        viewModelScope.launch {
            when (val res = container.invoicesApi.downloadBatchPdf(batch.id)) {
                is ApiResult.Success -> {
                    val fileName = InvoicesApi.sanitizeBatchFilename(batch.name)
                    container.pdfHelper.sharePdf(uiContext, fileName, res.data)
                        .onFailure { err ->
                            container.notificationStore.send(
                                NotificationType.Error,
                                "Error al compartir",
                                err.message.orEmpty(),
                            )
                        }
                }
                is ApiResult.Failure -> {
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo obtener el PDF",
                        res.message,
                    )
                }
            }
            busyBatchId = null
        }
    }

    fun openPayment(invoice: GlobalInvoice) {
        paymentForm = GlobalPaymentFormState(
            invoice = invoice,
            amount = formatMoneyInputInitial(invoice.remainingAmount),
        )
    }

    fun updatePayment(transform: (GlobalPaymentFormState) -> GlobalPaymentFormState) {
        paymentForm = paymentForm?.let(transform)
    }

    fun closePayment() {
        if (paymentForm?.saving == true) return
        paymentForm = null
    }

    fun submitPayment() {
        val current = paymentForm ?: return
        if (current.saving) return
        val amount = parsePositiveMoney(current.amount, "Monto", allowZero = false).getOrElse {
            container.notificationStore.send(
                NotificationType.Warning,
                "Monto inválido",
                it.message ?: "Ingresa un monto mayor a 0",
            )
            return
        }

        paymentForm = current.copy(saving = true)
        viewModelScope.launch {
            val payload = RecordPaymentPayload(
                amount = amount,
                method = current.method,
                reference = current.reference.trim().takeIf { it.isNotEmpty() },
                notes = current.notes.trim().takeIf { it.isNotEmpty() },
            )
            when (
                val res = container.billingApi.recordInvoicePayment(
                    current.invoice.customerId,
                    current.invoice.id,
                    payload,
                )
            ) {
                is ApiResult.Success -> {
                    container.invoiceStore.applyUpdatedInvoice(res.data)
                    container.customerStore.upsertInvoice(current.invoice.customerId, res.data)
                    container.customerStore.refreshCustomerAndSummary(current.invoice.customerId)
                    container.dashboardStore.invalidate()
                    paymentForm = null
                    container.notificationStore.send(
                        NotificationType.Success,
                        "Abono registrado",
                        "Factura #${res.data.invoiceNumber} · ${formatColones(amount)}",
                    )
                }
                is ApiResult.Failure -> {
                    paymentForm = paymentForm?.copy(saving = false)
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo registrar el abono",
                        res.message,
                    )
                }
            }
        }
    }

    fun markInvoicePaid(invoice: GlobalInvoice) {
        if (busyInvoiceId != null) return
        busyInvoiceId = invoice.id
        viewModelScope.launch {
            val payload = RecordPaymentPayload(amount = invoice.remainingAmount, method = "SINPE")
            when (
                val res = container.billingApi.recordInvoicePayment(
                    invoice.customerId,
                    invoice.id,
                    payload,
                )
            ) {
                is ApiResult.Success -> {
                    container.invoiceStore.applyUpdatedInvoice(res.data)
                    container.customerStore.upsertInvoice(invoice.customerId, res.data)
                    container.customerStore.refreshCustomerAndSummary(invoice.customerId)
                    container.dashboardStore.invalidate()
                    container.notificationStore.send(
                        NotificationType.Success,
                        "Factura pagada",
                        "Factura #${res.data.invoiceNumber}",
                    )
                }
                is ApiResult.Failure -> {
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo marcar pagada",
                        res.message,
                    )
                }
            }
            busyInvoiceId = null
        }
    }

    fun downloadInvoicePdf(invoice: GlobalInvoice) {
        if (busyInvoiceId != null) return
        busyInvoiceId = invoice.id
        viewModelScope.launch {
            when (val res = container.billingApi.downloadInvoicePdf(invoice.customerId, invoice.id)) {
                is ApiResult.Success -> {
                    val fileName = InvoicesApi.invoiceFilename(invoice.invoiceNumber)
                    container.pdfHelper.saveToDownloads(fileName, res.data)
                        .onSuccess { path ->
                            container.notificationStore.send(
                                NotificationType.Success,
                                "PDF guardado",
                                path,
                            )
                        }
                        .onFailure { err ->
                            container.notificationStore.send(
                                NotificationType.Error,
                                "Error al guardar PDF",
                                err.message.orEmpty(),
                            )
                        }
                }
                is ApiResult.Failure -> {
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo descargar PDF",
                        res.message,
                    )
                }
            }
            busyInvoiceId = null
        }
    }

    fun printInvoicePdf(uiContext: Context, invoice: GlobalInvoice) {
        if (busyInvoiceId != null) return
        busyInvoiceId = invoice.id
        viewModelScope.launch {
            when (val res = container.billingApi.downloadInvoicePdf(invoice.customerId, invoice.id)) {
                is ApiResult.Success -> {
                    val fileName = InvoicesApi.invoiceFilename(invoice.invoiceNumber)
                    container.pdfHelper.printPdf(
                        uiContext = uiContext,
                        jobName = "Factura #${invoice.invoiceNumber}",
                        fileName = fileName,
                        bytes = res.data,
                    ).onFailure { err ->
                        container.notificationStore.send(
                            NotificationType.Error,
                            "Error al imprimir",
                            err.message.orEmpty(),
                        )
                    }
                }
                is ApiResult.Failure -> {
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo obtener el PDF",
                        res.message,
                    )
                }
            }
            busyInvoiceId = null
        }
    }

    fun shareInvoicePdf(uiContext: Context, invoice: GlobalInvoice) {
        if (busyInvoiceId != null) return
        busyInvoiceId = invoice.id
        viewModelScope.launch {
            when (val res = container.billingApi.downloadInvoicePdf(invoice.customerId, invoice.id)) {
                is ApiResult.Success -> {
                    val fileName = InvoicesApi.invoiceFilename(invoice.invoiceNumber)
                    container.pdfHelper.sharePdf(uiContext, fileName, res.data)
                        .onFailure { err ->
                            container.notificationStore.send(
                                NotificationType.Error,
                                "Error al compartir",
                                err.message.orEmpty(),
                            )
                        }
                }
                is ApiResult.Failure -> {
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo obtener el PDF",
                        res.message,
                    )
                }
            }
            busyInvoiceId = null
        }
    }
}
