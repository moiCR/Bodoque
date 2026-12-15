package dev.moicr.bodoque.ui.screens.products

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.moicr.bodoque.AppContainer
import dev.moicr.bodoque.data.api.ApiResult
import dev.moicr.bodoque.data.api.Product
import dev.moicr.bodoque.data.api.SaveProductPayload
import dev.moicr.bodoque.data.store.NotificationType
import dev.moicr.bodoque.ui.components.formatMoneyInputInitial
import dev.moicr.bodoque.ui.components.parsePositiveMoney
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

data class ProductFormState(
    val editingId: String? = null,
    val code: String = "",
    val name: String = "",
    val defaultPrice: String = "",
    val color: String = "",
    val size: String = "",
    val designRef: String = "",
    val saving: Boolean = false,
)

class ProductsViewModel(
    private val container: AppContainer,
) : ViewModel() {
    val catalogState: StateFlow<dev.moicr.bodoque.data.store.ProductCatalogState> =
        container.productStore.state.stateIn(
            scope = viewModelScope,
            started = SharingStarted.Eagerly,
            initialValue = container.productStore.state.value,
        )

    var searchQuery by mutableStateOf("")
        private set
    var includeInactive by mutableStateOf(false)
        private set
    var loading by mutableStateOf(false)
        private set
    var refreshing by mutableStateOf(false)
        private set
    var busyProductId by mutableStateOf<String?>(null)
        private set
    var error by mutableStateOf<String?>(null)
        private set
    var formState by mutableStateOf<ProductFormState?>(null)
        private set

    init {
        ensureLoaded()
    }

    fun ensureLoaded() {
        val current = catalogState.value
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
        val hasCache = if (includeInactive) catalogState.value.allLoaded else catalogState.value.activeLoaded
        if (!hasCache) {
            fetch(forceRefresh = false, isPull = false)
        }
    }

    private fun fetch(forceRefresh: Boolean, isPull: Boolean) {
        viewModelScope.launch {
            if (isPull) refreshing = true else loading = true
            error = null
            when (val res = container.productStore.loadProducts(includeInactive, forceRefresh)) {
                is ApiResult.Success -> error = null
                is ApiResult.Failure -> {
                    error = res.message
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudieron cargar productos",
                        res.message,
                    )
                }
            }
            loading = false
            refreshing = false
        }
    }

    fun filteredProducts(): List<Product> {
        val base = if (includeInactive) {
            catalogState.value.products
        } else {
            catalogState.value.products.filter { it.isActive }
        }
        val q = searchQuery.trim().lowercase()
        if (q.isEmpty()) return base
        return base.filter { p ->
            p.name.lowercase().contains(q) ||
                p.code.lowercase().contains(q) ||
                p.color.orEmpty().lowercase().contains(q) ||
                p.size.orEmpty().lowercase().contains(q) ||
                p.designRef.orEmpty().lowercase().contains(q)
        }
    }

    fun openCreateForm() {
        formState = ProductFormState()
    }

    fun openEditForm(product: Product) {
        formState = ProductFormState(
            editingId = product.id,
            code = product.code,
            name = product.name,
            defaultPrice = formatMoneyInputInitial(product.defaultPrice),
            color = product.color.orEmpty(),
            size = product.size.orEmpty(),
            designRef = product.designRef.orEmpty(),
        )
    }

    fun updateForm(transform: (ProductFormState) -> ProductFormState) {
        formState = formState?.let(transform)
    }

    fun closeForm() {
        if (formState?.saving == true) return
        formState = null
    }

    fun submitForm() {
        val current = formState ?: return
        if (current.saving) return

        val code = current.code.trim()
        val name = current.name.trim()
        if (code.isEmpty() || name.isEmpty()) {
            container.notificationStore.send(
                NotificationType.Warning,
                "Campos requeridos",
                "Código y nombre son obligatorios.",
            )
            return
        }

        val priceFormatted = parsePositiveMoney(current.defaultPrice, "Precio base", allowZero = false)
            .getOrElse {
                container.notificationStore.send(
                    NotificationType.Warning,
                    "Precio inválido",
                    it.message ?: "Ingresa un precio válido mayor a 0",
                )
                return
            }

        val payload = SaveProductPayload(
            code = code,
            name = name,
            color = current.color.trim().takeIf { it.isNotEmpty() },
            size = current.size.trim().takeIf { it.isNotEmpty() },
            designRef = current.designRef.trim().takeIf { it.isNotEmpty() },
            defaultPrice = priceFormatted,
        )

        formState = current.copy(saving = true)
        viewModelScope.launch {
            val res = if (current.editingId == null) {
                container.productsApi.createProduct(payload)
            } else {
                container.productsApi.updateProduct(current.editingId, payload)
            }
            when (res) {
                is ApiResult.Success -> {
                    container.productStore.upsert(res.data)
                    formState = null
                    container.notificationStore.send(
                        NotificationType.Success,
                        if (current.editingId == null) "Producto creado" else "Producto actualizado",
                        res.data.name,
                    )
                }
                is ApiResult.Failure -> {
                    formState = formState?.copy(saving = false)
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo guardar el producto",
                        res.message,
                    )
                }
            }
        }
    }

    fun toggleProductActive(product: Product) {
        if (busyProductId != null) return
        val nextActive = !product.isActive
        busyProductId = product.id
        viewModelScope.launch {
            when (val res = container.productsApi.setProductActive(product.id, nextActive)) {
                is ApiResult.Success -> {
                    container.productStore.upsert(res.data)
                    container.notificationStore.send(
                        NotificationType.Success,
                        if (nextActive) "Producto reactivado" else "Producto desactivado",
                        res.data.name,
                    )
                }
                is ApiResult.Failure -> {
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo cambiar estado",
                        res.message,
                    )
                }
            }
            busyProductId = null
        }
    }
}
