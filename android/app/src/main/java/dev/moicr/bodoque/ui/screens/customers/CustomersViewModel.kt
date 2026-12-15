package dev.moicr.bodoque.ui.screens.customers

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.moicr.bodoque.AppContainer
import dev.moicr.bodoque.data.api.ApiResult
import dev.moicr.bodoque.data.api.Customer
import dev.moicr.bodoque.data.api.SaveCustomerPayload
import dev.moicr.bodoque.data.location.LocationHelper
import dev.moicr.bodoque.data.store.NotificationType
import dev.moicr.bodoque.ui.components.TravelDestination
import dev.moicr.bodoque.ui.components.formatMoneyInputInitial
import dev.moicr.bodoque.ui.components.parsePositiveMoney
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

data class CustomerFormState(
    val editingId: String? = null,
    val name: String = "",
    val phone: String = "",
    val email: String = "",
    val address: String = "",
    val latitude: Double? = null,
    val longitude: Double? = null,
    val defaultShipping: String = "0",
    val notes: String = "",
    val locating: Boolean = false,
    val saving: Boolean = false,
)

class CustomersViewModel(
    private val container: AppContainer,
) : ViewModel() {
    val locationHelper: LocationHelper
        get() = container.locationHelper

    val listState: StateFlow<dev.moicr.bodoque.data.store.CustomerListState> =
        container.customerStore.listState.stateIn(
            scope = viewModelScope,
            started = SharingStarted.Eagerly,
            initialValue = container.customerStore.listState.value,
        )

    var searchQuery by mutableStateOf("")
        private set
    var includeInactive by mutableStateOf(false)
        private set
    var loading by mutableStateOf(false)
        private set
    var refreshing by mutableStateOf(false)
        private set
    var error by mutableStateOf<String?>(null)
        private set
    var formState by mutableStateOf<CustomerFormState?>(null)
        private set
    var travelDestination by mutableStateOf<TravelDestination?>(null)
        private set

    init {
        ensureLoaded()
    }

    fun ensureLoaded() {
        val current = listState.value
        val hasCache = if (includeInactive) current.allLoaded else current.activeLoaded
        if (hasCache || loading) return
        fetch(forceRefresh = false, isPull = false)
    }

    fun refresh() {
        fetch(forceRefresh = true, isPull = true)
    }

    fun onQueryChange(value: String) {
        searchQuery = value
    }

    fun toggleIncludeInactive() {
        includeInactive = !includeInactive
        val hasCache = if (includeInactive) listState.value.allLoaded else listState.value.activeLoaded
        if (!hasCache) {
            fetch(forceRefresh = false, isPull = false)
        }
    }

    private fun fetch(forceRefresh: Boolean, isPull: Boolean) {
        viewModelScope.launch {
            if (isPull) refreshing = true else loading = true
            error = null
            when (val res = container.customerStore.loadCustomers(includeInactive, forceRefresh)) {
                is ApiResult.Success -> error = null
                is ApiResult.Failure -> {
                    error = res.message
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudieron cargar clientes",
                        res.message,
                    )
                }
            }
            loading = false
            refreshing = false
        }
    }

    fun filteredCustomers(): List<Customer> {
        val base = if (includeInactive) {
            listState.value.customers
        } else {
            listState.value.customers.filter { it.isActive }
        }
        val q = searchQuery.trim().lowercase()
        if (q.isEmpty()) return base
        return base.filter { c ->
            c.name.lowercase().contains(q) ||
                c.phone.orEmpty().lowercase().contains(q) ||
                c.address.orEmpty().lowercase().contains(q) ||
                c.email.orEmpty().lowercase().contains(q)
        }
    }

    fun openTravelChooser(customer: Customer) {
        val lat = customer.latitude ?: return
        val lng = customer.longitude ?: return
        travelDestination = TravelDestination(
            customerName = customer.name,
            address = customer.address,
            latitude = lat,
            longitude = lng,
        )
    }

    fun closeTravelChooser() {
        travelDestination = null
    }

    fun notifyLocationDenied() {
        container.notificationStore.send(
            NotificationType.Warning,
            "Permiso requerido",
            "Autoriza el acceso a la ubicación para guardar las coordenadas GPS.",
        )
    }

    fun notifyError(message: String) {
        container.notificationStore.send(
            NotificationType.Error,
            "No se pudo completar la acción",
            message,
        )
    }

    fun openCreateForm() {
        formState = CustomerFormState()
    }

    fun openEditForm(customer: Customer) {
        formState = CustomerFormState(
            editingId = customer.id,
            name = customer.name,
            phone = customer.phone.orEmpty(),
            email = customer.email.orEmpty(),
            address = customer.address.orEmpty(),
            latitude = customer.latitude,
            longitude = customer.longitude,
            defaultShipping = formatMoneyInputInitial(customer.defaultShipping).ifEmpty { "0" },
            notes = customer.notes.orEmpty(),
        )
    }

    fun closeForm() {
        if (formState?.saving == true) return
        formState = null
    }

    fun updateForm(transform: (CustomerFormState) -> CustomerFormState) {
        formState = formState?.let(transform)
    }

    fun captureLocationForForm() {
        val current = formState ?: return
        if (current.locating || current.saving) return
        formState = current.copy(locating = true)
        viewModelScope.launch {
            container.locationHelper.fetchCurrentLocation()
                .onSuccess { coords ->
                    formState = formState?.copy(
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
                    formState = formState?.copy(locating = false)
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo obtener GPS",
                        err.message.orEmpty(),
                    )
                }
        }
    }

    fun clearLocationInForm() {
        formState = formState?.copy(latitude = null, longitude = null)
    }

    fun submitForm() {
        val current = formState ?: return
        if (current.saving) return

        val trimmedName = current.name.trim()
        if (trimmedName.isEmpty()) {
            container.notificationStore.send(
                NotificationType.Warning,
                "Nombre requerido",
                "Ingresa el nombre del cliente.",
            )
            return
        }

        val shippingRaw = current.defaultShipping.trim().ifEmpty { "0" }
        val shippingRes = parsePositiveMoney(shippingRaw, "Envío base", allowZero = true)
        val shippingFormatted = shippingRes.getOrElse { err ->
            container.notificationStore.send(
                NotificationType.Warning,
                "Monto inválido",
                err.message ?: "Revisa el envío base",
            )
            return
        }

        val payload = SaveCustomerPayload(
            name = trimmedName,
            phone = current.phone.trim().takeIf { it.isNotEmpty() },
            email = current.email.trim().takeIf { it.isNotEmpty() },
            address = current.address.trim().takeIf { it.isNotEmpty() },
            latitude = current.latitude,
            longitude = current.longitude,
            defaultShipping = shippingFormatted,
            notes = current.notes.trim().takeIf { it.isNotEmpty() },
        )

        formState = current.copy(saving = true)
        viewModelScope.launch {
            val res = if (current.editingId == null) {
                container.customersApi.createCustomer(payload)
            } else {
                container.customersApi.updateCustomer(current.editingId, payload)
            }
            when (res) {
                is ApiResult.Success -> {
                    container.customerStore.upsertCustomer(res.data)
                    formState = null
                    container.notificationStore.send(
                        NotificationType.Success,
                        if (current.editingId == null) "Cliente creado" else "Cliente actualizado",
                        res.data.name,
                    )
                }
                is ApiResult.Failure -> {
                    formState = formState?.copy(saving = false)
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo guardar",
                        res.message,
                    )
                }
            }
        }
    }
}
