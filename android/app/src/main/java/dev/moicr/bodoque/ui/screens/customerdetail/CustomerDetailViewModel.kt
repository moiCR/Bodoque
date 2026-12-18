package dev.moicr.bodoque.ui.screens.customerdetail

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.moicr.bodoque.AppContainer
import dev.moicr.bodoque.data.api.ApiResult
import dev.moicr.bodoque.data.api.CreatePurchasePayload
import dev.moicr.bodoque.data.api.CustomerInvoice
import dev.moicr.bodoque.data.api.GenerateInvoicePayload
import dev.moicr.bodoque.data.api.InvoicesApi
import dev.moicr.bodoque.data.api.PayPurchasePayload
import dev.moicr.bodoque.data.api.Product
import dev.moicr.bodoque.data.api.PurchaseItem
import dev.moicr.bodoque.data.api.RecordPaymentPayload
import dev.moicr.bodoque.data.api.SaveCustomerPayload
import dev.moicr.bodoque.data.location.LocationHelper
import dev.moicr.bodoque.data.store.CachedCustomerDetail
import dev.moicr.bodoque.data.store.NotificationType
import dev.moicr.bodoque.ui.components.TravelDestination
import dev.moicr.bodoque.ui.components.addDaysIso
import dev.moicr.bodoque.ui.components.formatColones
import dev.moicr.bodoque.ui.components.formatMoneyInputInitial
import dev.moicr.bodoque.ui.components.parsePositiveMoney
import dev.moicr.bodoque.ui.components.todayIsoDate
import dev.moicr.bodoque.ui.screens.customers.CustomerFormState
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

enum class CustomerTab(val label: String) {
    Overview("Inicio"),
    Purchases("Compras"),
    Invoices("Facturas"),
}

sealed interface PaymentTarget {
    data class Purchase(val item: PurchaseItem) : PaymentTarget
    data class Invoice(val invoice: CustomerInvoice) : PaymentTarget
}

data class PaymentFormState(
    val target: PaymentTarget,
    val amount: String,
    val method: String = "SINPE",
    val reference: String = "",
    val notes: String = "",
    val saving: Boolean = false,
)

data class PurchaseFormState(
    val selectedProduct: Product? = null,
    val quantity: Int = 1,
    val unitPrice: String = "",
    val note: String = "",
    val purchasedAt: String = todayIsoDate(),
    val saving: Boolean = false,
)

data class GenerateCustomerInvoiceFormState(
    val issueDate: String = todayIsoDate(),
    val dueDate: String = addDaysIso(todayIsoDate(), 7),
    val shippingCost: String = "0",
    val discount: String = "0",
    val notes: String = "",
    val saving: Boolean = false,
)

class CustomerDetailViewModel(
    private val container: AppContainer,
    private val customerId: String,
) : ViewModel() {

    val locationHelper: LocationHelper
        get() = container.locationHelper

    val detail: StateFlow<CachedCustomerDetail?> =
        container.customerStore.details
            .map { it[customerId] }
            .stateIn(
                scope = viewModelScope,
                started = SharingStarted.Eagerly,
                initialValue = container.customerStore.details.value[customerId],
            )

    val productsCatalog: StateFlow<dev.moicr.bodoque.data.store.ProductCatalogState> =
        container.productStore.state.stateIn(
            scope = viewModelScope,
            started = SharingStarted.Eagerly,
            initialValue = container.productStore.state.value,
        )

    var loading by mutableStateOf(false)
        private set
    var refreshing by mutableStateOf(false)
        private set
    var productsLoading by mutableStateOf(false)
        private set
    var error by mutableStateOf<String?>(null)
        private set

    var purchaseBusyId by mutableStateOf<String?>(null)
        private set
    var invoiceBusyId by mutableStateOf<String?>(null)
        private set
    var activeToggleBusy by mutableStateOf(false)
        private set
    var locationBusy by mutableStateOf(false)
        private set

    var travelDestination by mutableStateOf<TravelDestination?>(null)
        private set
    var editCustomerForm by mutableStateOf<CustomerFormState?>(null)
        private set
    var purchaseForm by mutableStateOf<PurchaseFormState?>(null)
        private set
    var paymentForm by mutableStateOf<PaymentFormState?>(null)
        private set
    var generateInvoiceForm by mutableStateOf<GenerateCustomerInvoiceFormState?>(null)
        private set

    init {
        ensureLoaded()
    }

    fun ensureLoaded() {
        val cached = detail.value
        if (cached != null && cached.purchasesLoaded && cached.invoicesLoaded) return
        fetch(forceRefresh = false, isPull = false)
    }

    fun refresh() {
        fetch(forceRefresh = true, isPull = true)
    }

    private fun fetch(forceRefresh: Boolean, isPull: Boolean) {
        viewModelScope.launch {
            if (isPull) refreshing = true else loading = true
            error = null
            when (val res = container.customerStore.loadDetail(customerId, forceRefresh)) {
                is ApiResult.Success -> error = null
                is ApiResult.Failure -> {
                    error = res.message
                    container.notificationStore.send(
                        NotificationType.Error,
                        "Error al cargar cliente",
                        res.message,
                    )
                }
            }
            loading = false
            refreshing = false
        }
    }

    fun openEditCustomer() {
        val c = detail.value?.customer ?: return
        editCustomerForm = CustomerFormState(
            editingId = c.id,
            name = c.name,
            phone = c.phone.orEmpty(),
            email = c.email.orEmpty(),
            address = c.address.orEmpty(),
            latitude = c.latitude,
            longitude = c.longitude,
            defaultShipping = formatMoneyInputInitial(c.defaultShipping).ifEmpty { "0" },
            notes = c.notes.orEmpty(),
        )
    }

    fun captureEditFormLocation() {
        val current = editCustomerForm ?: return
        if (current.locating || current.saving) return
        editCustomerForm = current.copy(locating = true)
        viewModelScope.launch {
            container.locationHelper.fetchCurrentLocation()
                .onSuccess { coords ->
                    editCustomerForm = editCustomerForm?.copy(
                        latitude = coords.latitude,
                        longitude = coords.longitude,
                        locating = false,
                    )
                    container.notificationStore.send(
                        NotificationType.Success,
                        "Ubicación capturada",
                        "Coordenadas GPS listas para guardar.",
                    )
                }
                .onFailure { err ->
                    editCustomerForm = editCustomerForm?.copy(locating = false)
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo obtener GPS",
                        err.message.orEmpty(),
                    )
                }
        }
    }

    fun clearEditFormLocation() {
        editCustomerForm = editCustomerForm?.copy(latitude = null, longitude = null)
    }

    fun captureAndSaveLocation() {
        if (locationBusy) return
        locationBusy = true
        viewModelScope.launch {
            val coords = container.locationHelper.fetchCurrentLocation().getOrElse { err ->
                locationBusy = false
                container.notificationStore.send(
                    NotificationType.Error,
                    "No se pudo obtener GPS",
                    err.message.orEmpty(),
                )
                return@launch
            }
            when (val res = container.customersApi.updateCustomerLocation(customerId, coords.latitude, coords.longitude)) {
                is ApiResult.Success -> {
                    container.customerStore.upsertCustomer(res.data)
                    container.notificationStore.send(
                        NotificationType.Success,
                        "Ubicación guardada",
                        "Coordenadas GPS actualizadas en ${res.data.name}.",
                    )
                }
                is ApiResult.Failure -> {
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo guardar la ubicación",
                        res.message,
                    )
                }
            }
            locationBusy = false
        }
    }

    fun clearSavedLocation() {
        if (locationBusy) return
        locationBusy = true
        viewModelScope.launch {
            when (val res = container.customersApi.updateCustomerLocation(customerId, null, null)) {
                is ApiResult.Success -> {
                    container.customerStore.upsertCustomer(res.data)
                    container.notificationStore.send(
                        NotificationType.Info,
                        "Ubicación eliminada",
                        res.data.name,
                    )
                }
                is ApiResult.Failure -> {
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo quitar la ubicación",
                        res.message,
                    )
                }
            }
            locationBusy = false
        }
    }

    fun openTravel() {
        val c = detail.value?.customer ?: return
        val lat = c.latitude ?: return
        val lng = c.longitude ?: return
        travelDestination = TravelDestination(
            customerName = c.name,
            address = c.address,
            latitude = lat,
            longitude = lng,
        )
    }

    fun closeTravel() {
        travelDestination = null
    }

    fun notifyLocationDenied() {
        container.notificationStore.send(
            NotificationType.Warning,
            "Permiso requerido",
            "Autoriza el acceso a la ubicación para guardar las coordenadas GPS.",
        )
    }

    fun notifyActionError(message: String) {
        container.notificationStore.send(
            NotificationType.Error,
            "No se pudo completar la acción",
            message,
        )
    }

    fun updateEditCustomer(transform: (CustomerFormState) -> CustomerFormState) {
        editCustomerForm = editCustomerForm?.let(transform)
    }

    fun closeEditCustomer() {
        if (editCustomerForm?.saving == true) return
        editCustomerForm = null
    }

    fun submitEditCustomer() {
        val current = editCustomerForm ?: return
        if (current.saving) return
        val name = current.name.trim()
        if (name.isEmpty()) {
            container.notificationStore.send(
                NotificationType.Warning,
                "Nombre requerido",
                "Ingresa el nombre del cliente.",
            )
            return
        }
        val shippingFormatted = parsePositiveMoney(
            current.defaultShipping.trim().ifEmpty { "0" },
            "Envío base",
        ).getOrElse {
            container.notificationStore.send(
                NotificationType.Warning,
                "Monto inválido",
                it.message ?: "Revisa el envío base",
            )
            return
        }

        editCustomerForm = current.copy(saving = true)
        viewModelScope.launch {
            val payload = SaveCustomerPayload(
                name = name,
                phone = current.phone.trim().takeIf { it.isNotEmpty() },
                email = current.email.trim().takeIf { it.isNotEmpty() },
                address = current.address.trim().takeIf { it.isNotEmpty() },
                latitude = current.latitude,
                longitude = current.longitude,
                defaultShipping = shippingFormatted,
                notes = current.notes.trim().takeIf { it.isNotEmpty() },
            )
            when (val res = container.customersApi.updateCustomer(customerId, payload)) {
                is ApiResult.Success -> {
                    container.customerStore.upsertCustomer(res.data)
                    container.dashboardStore.invalidate()
                    editCustomerForm = null
                    container.notificationStore.send(
                        NotificationType.Success,
                        "Cliente actualizado",
                        res.data.name,
                    )
                }
                is ApiResult.Failure -> {
                    editCustomerForm = editCustomerForm?.copy(saving = false)
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo actualizar",
                        res.message,
                    )
                }
            }
        }
    }

    fun toggleCustomerActive() {
        val c = detail.value?.customer ?: return
        if (activeToggleBusy) return
        val nextActive = !c.isActive
        activeToggleBusy = true
        viewModelScope.launch {
            when (val res = container.customersApi.setCustomerActive(customerId, nextActive)) {
                is ApiResult.Success -> {
                    container.customerStore.upsertCustomer(res.data)
                    container.notificationStore.send(
                        NotificationType.Success,
                        if (nextActive) "Cliente reactivado" else "Cliente desactivado",
                        res.data.name,
                    )
                }
                is ApiResult.Failure -> {
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo cambiar el estado",
                        res.message,
                    )
                }
            }
            activeToggleBusy = false
        }
    }

    fun openPurchaseForm() {
        val activeProducts = productsCatalog.value.products.filter { it.isActive }
        val defaultProduct = activeProducts.firstOrNull()
        purchaseForm = PurchaseFormState(
            selectedProduct = defaultProduct,
            quantity = 1,
            unitPrice = defaultProduct?.let { formatMoneyInputInitial(it.defaultPrice) }.orEmpty(),
            purchasedAt = todayIsoDate(),
        )
        if (!productsCatalog.value.activeLoaded) {
            productsLoading = true
            viewModelScope.launch {
                when (val res = container.productStore.activeProducts()) {
                    is ApiResult.Success -> {
                        val first = res.data.firstOrNull()
                        purchaseForm = purchaseForm?.let { form ->
                            if (form.selectedProduct == null && first != null) {
                                form.copy(
                                    selectedProduct = first,
                                    unitPrice = formatMoneyInputInitial(first.defaultPrice),
                                )
                            } else {
                                form
                            }
                        }
                    }
                    is ApiResult.Failure -> {
                        container.notificationStore.send(
                            NotificationType.Error,
                            "No se pudo cargar el catálogo",
                            res.message,
                        )
                    }
                }
                productsLoading = false
            }
        }
    }

    fun selectProductForPurchase(product: Product) {
        purchaseForm = purchaseForm?.copy(
            selectedProduct = product,
            unitPrice = formatMoneyInputInitial(product.defaultPrice),
        )
    }

    fun updatePurchaseForm(transform: (PurchaseFormState) -> PurchaseFormState) {
        purchaseForm = purchaseForm?.let(transform)
    }

    fun closePurchaseForm() {
        if (purchaseForm?.saving == true) return
        purchaseForm = null
    }

    fun submitPurchase() {
        val current = purchaseForm ?: return
        if (current.saving) return
        val product = current.selectedProduct ?: run {
            container.notificationStore.send(
                NotificationType.Warning,
                "Producto requerido",
                "Selecciona un producto del catálogo.",
            )
            return
        }
        val priceFormatted = parsePositiveMoney(current.unitPrice, "Precio unitario", allowZero = false)
            .getOrElse {
                container.notificationStore.send(
                    NotificationType.Warning,
                    "Precio inválido",
                    it.message ?: "Revisa el precio",
                )
                return
            }

        val variant = product.variantSummary().takeIf { it.isNotEmpty() }
        val payload = CreatePurchasePayload(
            productId = product.id,
            description = product.name,
            productCode = product.code.takeIf { it.isNotBlank() },
            variantLabel = variant,
            note = current.note.trim().takeIf { it.isNotEmpty() },
            quantity = current.quantity.coerceAtLeast(1),
            unitPrice = priceFormatted,
            purchasedAt = current.purchasedAt.trim().ifEmpty { todayIsoDate() },
        )

        purchaseForm = current.copy(saving = true)
        viewModelScope.launch {
            when (val res = container.billingApi.createCustomerPurchase(customerId, payload)) {
                is ApiResult.Success -> {
                    container.customerStore.upsertPurchase(customerId, res.data)
                    container.customerStore.refreshCustomerAndSummary(customerId)
                    container.dashboardStore.invalidate()
                    purchaseForm = null
                    container.notificationStore.send(
                        NotificationType.Success,
                        "Compra agregada",
                        "${res.data.quantity}× ${res.data.description}",
                    )
                }
                is ApiResult.Failure -> {
                    purchaseForm = purchaseForm?.copy(saving = false)
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo registrar la compra",
                        res.message,
                    )
                }
            }
        }
    }

    fun toggleDelivered(item: PurchaseItem) {
        if (purchaseBusyId != null) return
        val next = !item.isDelivered
        purchaseBusyId = item.id
        viewModelScope.launch {
            when (val res = container.billingApi.togglePurchaseDelivered(customerId, item.id, next)) {
                is ApiResult.Success -> {
                    container.customerStore.upsertPurchase(customerId, res.data)
                    container.dashboardStore.invalidate()
                    container.notificationStore.send(
                        NotificationType.Success,
                        if (next) "Marcado como entregado" else "Marcado pendiente de entrega",
                        res.data.description,
                    )
                }
                is ApiResult.Failure -> {
                    container.notificationStore.send(
                        NotificationType.Error,
                        "Error al actualizar entrega",
                        res.message,
                    )
                }
            }
            purchaseBusyId = null
        }
    }

    fun markPurchasePaid(item: PurchaseItem) {
        if (purchaseBusyId != null) return
        purchaseBusyId = item.id
        viewModelScope.launch {
            val payload = PayPurchasePayload(markFull = true, method = "SINPE")
            when (val res = container.billingApi.payCustomerPurchase(customerId, item.id, payload)) {
                is ApiResult.Success -> {
                    container.customerStore.refreshPurchases(customerId)
                    container.customerStore.loadDetail(customerId, forceRefresh = true)
                    container.dashboardStore.invalidate()
                    container.notificationStore.send(
                        NotificationType.Success,
                        "Compra pagada",
                        res.data.description,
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
            purchaseBusyId = null
        }
    }

    fun deletePurchase(item: PurchaseItem) {
        if (purchaseBusyId != null) return
        purchaseBusyId = item.id
        viewModelScope.launch {
            when (val res = container.billingApi.deleteCustomerPurchase(customerId, item.id)) {
                is ApiResult.Success -> {
                    container.customerStore.removePurchase(customerId, item.id)
                    container.customerStore.refreshCustomerAndSummary(customerId)
                    container.dashboardStore.invalidate()
                    container.notificationStore.send(
                        NotificationType.Success,
                        "Compra eliminada",
                        item.description,
                    )
                }
                is ApiResult.Failure -> {
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo eliminar",
                        res.message,
                    )
                }
            }
            purchaseBusyId = null
        }
    }

    fun openPurchasePayment(item: PurchaseItem) {
        paymentForm = PaymentFormState(
            target = PaymentTarget.Purchase(item),
            amount = formatMoneyInputInitial(item.remainingAmount),
        )
    }

    fun openInvoicePayment(invoice: CustomerInvoice) {
        paymentForm = PaymentFormState(
            target = PaymentTarget.Invoice(invoice),
            amount = formatMoneyInputInitial(invoice.remainingAmount),
        )
    }

    fun updatePaymentForm(transform: (PaymentFormState) -> PaymentFormState) {
        paymentForm = paymentForm?.let(transform)
    }

    fun closePaymentForm() {
        if (paymentForm?.saving == true) return
        paymentForm = null
    }

    fun submitPayment() {
        val current = paymentForm ?: return
        if (current.saving) return
        val amountFormatted = parsePositiveMoney(current.amount, "Monto", allowZero = false)
            .getOrElse {
                container.notificationStore.send(
                    NotificationType.Warning,
                    "Monto inválido",
                    it.message ?: "Ingresa un monto mayor a 0",
                )
                return
            }

        paymentForm = current.copy(saving = true)
        viewModelScope.launch {
            when (val target = current.target) {
                is PaymentTarget.Purchase -> {
                    val payload = PayPurchasePayload(
                        amount = amountFormatted,
                        method = current.method,
                        reference = current.reference.trim().takeIf { it.isNotEmpty() },
                        notes = current.notes.trim().takeIf { it.isNotEmpty() },
                    )
                    when (val res = container.billingApi.payCustomerPurchase(customerId, target.item.id, payload)) {
                        is ApiResult.Success -> {
                            container.customerStore.loadDetail(customerId, forceRefresh = true)
                            container.dashboardStore.invalidate()
                            paymentForm = null
                            container.notificationStore.send(
                                NotificationType.Success,
                                "Abono registrado",
                                "${formatColones(amountFormatted)} en ${target.item.description}",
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
                is PaymentTarget.Invoice -> {
                    val payload = RecordPaymentPayload(
                        amount = amountFormatted,
                        method = current.method,
                        reference = current.reference.trim().takeIf { it.isNotEmpty() },
                        notes = current.notes.trim().takeIf { it.isNotEmpty() },
                    )
                    when (val res = container.billingApi.recordInvoicePayment(customerId, target.invoice.id, payload)) {
                        is ApiResult.Success -> {
                            container.customerStore.upsertInvoice(customerId, res.data)
                            container.invoiceStore.applyUpdatedInvoice(res.data)
                            container.customerStore.refreshCustomerAndSummary(customerId)
                            container.dashboardStore.invalidate()
                            paymentForm = null
                            container.notificationStore.send(
                                NotificationType.Success,
                                "Abono registrado",
                                "Factura #${res.data.invoiceNumber} · ${formatColones(amountFormatted)}",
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
        }
    }

    fun markInvoicePaid(invoice: CustomerInvoice) {
        if (invoiceBusyId != null) return
        invoiceBusyId = invoice.id
        viewModelScope.launch {
            val payload = RecordPaymentPayload(
                amount = invoice.remainingAmount,
                method = "SINPE",
            )
            when (val res = container.billingApi.recordInvoicePayment(customerId, invoice.id, payload)) {
                is ApiResult.Success -> {
                    container.customerStore.upsertInvoice(customerId, res.data)
                    container.invoiceStore.applyUpdatedInvoice(res.data)
                    container.customerStore.refreshCustomerAndSummary(customerId)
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
            invoiceBusyId = null
        }
    }

    fun openGenerateInvoiceForm() {
        val shippingDefault = detail.value?.customer?.defaultShipping
            ?.let { formatMoneyInputInitial(it).ifEmpty { "0" } } ?: "0"
        val issue = todayIsoDate()
        generateInvoiceForm = GenerateCustomerInvoiceFormState(
            issueDate = issue,
            dueDate = addDaysIso(issue, 7),
            shippingCost = shippingDefault,
        )
    }

    fun updateGenerateInvoiceForm(
        transform: (GenerateCustomerInvoiceFormState) -> GenerateCustomerInvoiceFormState,
    ) {
        generateInvoiceForm = generateInvoiceForm?.let(transform)
    }

    fun closeGenerateInvoiceForm() {
        if (generateInvoiceForm?.saving == true) return
        generateInvoiceForm = null
    }

    fun submitGenerateInvoice() {
        val current = generateInvoiceForm ?: return
        if (current.saving) return
        val shipping = parsePositiveMoney(current.shippingCost.ifBlank { "0" }, "Envío")
            .getOrElse {
                container.notificationStore.send(NotificationType.Warning, "Envío inválido", it.message.orEmpty())
                return
            }
        val discount = parsePositiveMoney(current.discount.ifBlank { "0" }, "Descuento")
            .getOrElse {
                container.notificationStore.send(NotificationType.Warning, "Descuento inválido", it.message.orEmpty())
                return
            }

        generateInvoiceForm = current.copy(saving = true)
        viewModelScope.launch {
            val payload = GenerateInvoicePayload(
                issueDate = current.issueDate.trim().ifEmpty { todayIsoDate() },
                dueDate = current.dueDate.trim().ifEmpty { addDaysIso(todayIsoDate(), 7) },
                shippingCost = shipping,
                discount = discount,
                notes = current.notes.trim().takeIf { it.isNotEmpty() },
            )
            when (val res = container.billingApi.generateCustomerInvoice(customerId, payload)) {
                is ApiResult.Success -> {
                    container.customerStore.loadDetail(customerId, forceRefresh = true)
                    container.dashboardStore.invalidate()
                    generateInvoiceForm = null
                    container.notificationStore.send(
                        NotificationType.Success,
                        "Factura generada",
                        "Factura #${res.data.invoiceNumber}",
                    )
                }
                is ApiResult.Failure -> {
                    generateInvoiceForm = generateInvoiceForm?.copy(saving = false)
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo generar la factura",
                        res.message,
                    )
                }
            }
        }
    }

    fun downloadInvoicePdf(invoice: CustomerInvoice) {
        if (invoiceBusyId != null) return
        invoiceBusyId = invoice.id
        viewModelScope.launch {
            when (val res = container.billingApi.downloadInvoicePdf(customerId, invoice.id)) {
                is ApiResult.Success -> {
                    val fileName = InvoicesApi.invoiceFilename(invoice.invoiceNumber)
                    val saved = container.pdfHelper.saveToDownloads(fileName, res.data)
                    saved.onSuccess { path ->
                        container.notificationStore.send(
                            NotificationType.Success,
                            "PDF guardado",
                            path,
                        )
                    }.onFailure { err ->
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
            invoiceBusyId = null
        }
    }

    fun printInvoicePdf(uiContext: Context, invoice: CustomerInvoice) {
        if (invoiceBusyId != null) return
        invoiceBusyId = invoice.id
        viewModelScope.launch {
            when (val res = container.billingApi.downloadInvoicePdf(customerId, invoice.id)) {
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
            invoiceBusyId = null
        }
    }

    fun shareInvoicePdf(uiContext: Context, invoice: CustomerInvoice) {
        if (invoiceBusyId != null) return
        invoiceBusyId = invoice.id
        viewModelScope.launch {
            when (val res = container.billingApi.downloadInvoicePdf(customerId, invoice.id)) {
                is ApiResult.Success -> {
                    val fileName = InvoicesApi.invoiceFilename(invoice.invoiceNumber)
                    container.pdfHelper.sharePdf(uiContext, fileName, res.data).onFailure { err ->
                        container.notificationStore.send(
                            NotificationType.Error,
                            "Error al compartir PDF",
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
            invoiceBusyId = null
        }
    }
}
