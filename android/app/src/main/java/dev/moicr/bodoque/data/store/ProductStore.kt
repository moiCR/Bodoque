package dev.moicr.bodoque.data.store

import dev.moicr.bodoque.data.api.ApiResult
import dev.moicr.bodoque.data.api.Product
import dev.moicr.bodoque.data.api.ProductsApi
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update

data class ProductCatalogState(
    val products: List<Product> = emptyList(),
    val activeLoaded: Boolean = false,
    val allLoaded: Boolean = false,
)

class ProductStore(private val productsApi: ProductsApi) {
    private val _state = MutableStateFlow(ProductCatalogState())
    val state: StateFlow<ProductCatalogState> = _state.asStateFlow()

    suspend fun loadProducts(
        includeInactive: Boolean,
        forceRefresh: Boolean = false,
    ): ApiResult<List<Product>> {
        val current = _state.value
        val hasCache = if (includeInactive) current.allLoaded else current.activeLoaded
        if (!forceRefresh && hasCache) {
            val filtered = if (includeInactive) current.products else current.products.filter { it.isActive }
            return ApiResult.Success(filtered)
        }

        return when (val res = productsApi.listProducts(query = "", includeInactive = includeInactive)) {
            is ApiResult.Success -> {
                val fetched = res.data
                _state.update { prev ->
                    if (includeInactive) {
                        prev.copy(
                            products = fetched,
                            activeLoaded = true,
                            allLoaded = true,
                        )
                    } else {
                        val inactive = prev.products.filter { !it.isActive }
                        val merged = if (prev.allLoaded) fetched + inactive else fetched
                        prev.copy(
                            products = merged,
                            activeLoaded = true,
                        )
                    }
                }
                ApiResult.Success(fetched)
            }
            is ApiResult.Failure -> res
        }
    }

    suspend fun activeProducts(forceRefresh: Boolean = false): ApiResult<List<Product>> =
        loadProducts(includeInactive = false, forceRefresh = forceRefresh)

    fun upsert(product: Product) {
        _state.update { prev ->
            val idx = prev.products.indexOfFirst { it.id == product.id }
            val next = if (idx >= 0) {
                prev.products.toMutableList().apply { set(idx, product) }
            } else {
                listOf(product) + prev.products
            }
            prev.copy(products = next)
        }
    }

    fun clear() {
        _state.value = ProductCatalogState()
    }
}
