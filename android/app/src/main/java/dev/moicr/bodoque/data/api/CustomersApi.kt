package dev.moicr.bodoque.data.api

import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import java.net.URLEncoder

@Serializable
data class Customer(
    val id: String,
    val name: String,
    val phone: String? = null,
    val email: String? = null,
    val address: String? = null,
    val latitude: Double? = null,
    val longitude: Double? = null,
    val defaultShipping: String = "0",
    val notes: String? = null,
    val isActive: Boolean = true,
    val productsCount: Long = 0L,
    val totalPaid: String = "0",
    val totalOwed: String = "0",
    val createdAt: String? = null,
    val updatedAt: String? = null,
)

@Serializable
data class SaveCustomerPayload(
    val name: String,
    val phone: String? = null,
    val email: String? = null,
    val address: String? = null,
    val latitude: Double? = null,
    val longitude: Double? = null,
    val defaultShipping: String? = null,
    val notes: String? = null,
)

@Serializable
data class UpdateCustomerLocationPayload(
    val latitude: Double?,
    val longitude: Double?,
)

@Serializable
data class ToggleActivePayload(
    val isActive: Boolean,
)

@Serializable
data class ListCustomersResponse(
    val customers: List<Customer>,
)

@Serializable
data class CustomerResponse(
    val customer: Customer,
)

class CustomersApi(private val api: ApiClient) {
    fun buildListPath(
        query: String,
        includeInactive: Boolean,
        limit: Int = 100,
        offset: Int = 0,
    ): String {
        val sb = StringBuilder("/customers?limit=").append(limit).append("&offset=").append(offset)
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

    suspend fun listCustomers(
        query: String = "",
        includeInactive: Boolean = false,
    ): ApiResult<List<Customer>> {
        return try {
            val pageSize = 100
            var offset = 0
            val all = mutableListOf<Customer>()
            while (true) {
                val path = buildListPath(query, includeInactive, pageSize, offset)
                val res = api.get(path)
                when (val decoded = api.decodeOrError<ListCustomersResponse>(res, "No se pudieron cargar los clientes")) {
                    is ApiResult.Success -> {
                        val batch = decoded.data.customers
                        all.addAll(batch)
                        if (batch.size < pageSize) break
                        offset += batch.size
                    }
                    is ApiResult.Failure -> return decoded
                }
            }
            ApiResult.Success(all)
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun getCustomer(id: String): ApiResult<Customer> {
        return try {
            val res = api.get("/customers/$id")
            when (val decoded = api.decodeOrError<CustomerResponse>(res, "No se pudo cargar el cliente")) {
                is ApiResult.Success -> ApiResult.Success(decoded.data.customer)
                is ApiResult.Failure -> decoded
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun createCustomer(payload: SaveCustomerPayload): ApiResult<Customer> {
        return try {
            val res = api.postJson("/customers", payload)
            when (val decoded = api.decodeOrError<CustomerResponse>(res, "No se pudo crear el cliente")) {
                is ApiResult.Success -> ApiResult.Success(decoded.data.customer)
                is ApiResult.Failure -> decoded
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun updateCustomer(id: String, payload: SaveCustomerPayload): ApiResult<Customer> {
        return try {
            val res = api.patchJson("/customers/$id", payload)
            when (val decoded = api.decodeOrError<CustomerResponse>(res, "No se pudo actualizar el cliente")) {
                is ApiResult.Success -> ApiResult.Success(decoded.data.customer)
                is ApiResult.Failure -> decoded
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun setCustomerActive(id: String, active: Boolean): ApiResult<Customer> {
        return try {
            val res = if (active) {
                api.patchJson("/customers/$id", ToggleActivePayload(isActive = true))
            } else {
                api.delete("/customers/$id")
            }
            val fallback = if (active) "No se pudo reactivar el cliente" else "No se pudo desactivar el cliente"
            when (val decoded = api.decodeOrError<CustomerResponse>(res, fallback)) {
                is ApiResult.Success -> ApiResult.Success(decoded.data.customer)
                is ApiResult.Failure -> decoded
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun updateCustomerLocation(
        id: String,
        latitude: Double?,
        longitude: Double?,
    ): ApiResult<Customer> {
        return try {
            val payload = UpdateCustomerLocationPayload(latitude = latitude, longitude = longitude)
            val bytes = ExplicitNullsJson.encodeToString(payload).toByteArray(Charsets.UTF_8)
            val res = api.execute("PATCH", "/customers/$id/location", bytes, hasBody = true)
            val fallback = if (latitude != null && longitude != null) {
                "No se pudo guardar la ubicación"
            } else {
                "No se pudo quitar la ubicación"
            }
            when (val decoded = api.decodeOrError<CustomerResponse>(res, fallback)) {
                is ApiResult.Success -> ApiResult.Success(decoded.data.customer)
                is ApiResult.Failure -> decoded
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    companion object {
        val ExplicitNullsJson = Json {
            ignoreUnknownKeys = true
            encodeDefaults = true
            explicitNulls = true
        }
    }
}
