package dev.moicr.bodoque.data.api

import kotlinx.serialization.Serializable
import java.net.URLEncoder

@Serializable
data class Product(
    val id: String,
    val code: String,
    val name: String,
    val color: String? = null,
    val size: String? = null,
    val designRef: String? = null,
    val defaultPrice: String,
    val isActive: Boolean = true,
) {
    fun variantSummary(): String {
        return listOfNotNull(
            color?.trim()?.takeIf { it.isNotEmpty() },
            size?.trim()?.takeIf { it.isNotEmpty() },
            designRef?.trim()?.takeIf { it.isNotEmpty() },
        ).joinToString(" · ")
    }
}

@Serializable
data class SaveProductPayload(
    val code: String,
    val name: String,
    val color: String? = null,
    val size: String? = null,
    val designRef: String? = null,
    val defaultPrice: String,
)

@Serializable
data class SetProductActivePayload(
    val isActive: Boolean,
)

@Serializable
data class ListProductsResponse(
    val products: List<Product>,
)

@Serializable
data class ProductResponse(
    val product: Product,
)

class ProductsApi(private val api: ApiClient) {
    fun buildListPath(
        query: String,
        includeInactive: Boolean,
        limit: Int = 100,
        offset: Int = 0,
    ): String {
        val clamped = limit.coerceIn(1, 100)
        val sb = StringBuilder("/products?limit=").append(clamped).append("&offset=").append(offset)
        if (includeInactive) {
            sb.append("&includeInactive=true")
        }
        val trimmed = query.trim()
        if (trimmed.isNotEmpty()) {
            val encoded = URLEncoder.encode(trimmed, "UTF-8").replace("+", "%20")
            sb.append("&q=").append(encoded)
        }
        return sb.toString()
    }

    suspend fun listProducts(
        query: String = "",
        includeInactive: Boolean = false,
        limit: Int = 100,
    ): ApiResult<List<Product>> {
        return try {
            val pageSize = limit.coerceIn(1, 100)
            var offset = 0
            val all = mutableListOf<Product>()
            while (true) {
                val path = buildListPath(query, includeInactive, pageSize, offset)
                val res = api.get(path)
                when (val decoded = api.decodeOrError<ListProductsResponse>(res, "No se pudieron cargar los productos")) {
                    is ApiResult.Success -> {
                        val batch = decoded.data.products
                        all.addAll(batch)
                        if (batch.size < pageSize || query.trim().isNotEmpty()) break
                        offset += pageSize
                    }
                    is ApiResult.Failure -> return decoded
                }
            }
            ApiResult.Success(all)
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun createProduct(payload: SaveProductPayload): ApiResult<Product> {
        return try {
            val res = api.postJson("/products", payload)
            when (val decoded = api.decodeOrError<ProductResponse>(res, "No se pudo crear el producto")) {
                is ApiResult.Success -> ApiResult.Success(decoded.data.product)
                is ApiResult.Failure -> decoded
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun updateProduct(id: String, payload: SaveProductPayload): ApiResult<Product> {
        return try {
            val res = api.patchJson("/products/$id", payload)
            when (val decoded = api.decodeOrError<ProductResponse>(res, "No se pudo actualizar el producto")) {
                is ApiResult.Success -> ApiResult.Success(decoded.data.product)
                is ApiResult.Failure -> decoded
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun setProductActive(id: String, isActive: Boolean): ApiResult<Product> {
        return try {
            val res = api.patchJson("/products/$id", SetProductActivePayload(isActive = isActive))
            when (val decoded = api.decodeOrError<ProductResponse>(res, "No se pudo cambiar el estado del producto")) {
                is ApiResult.Success -> ApiResult.Success(decoded.data.product)
                is ApiResult.Failure -> decoded
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }
}
