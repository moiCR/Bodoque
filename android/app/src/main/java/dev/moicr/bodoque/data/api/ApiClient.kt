package dev.moicr.bodoque.data.api

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import java.io.IOException
import java.util.UUID
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicReference

@Serializable
data class ApiErrorBody(
    val error: String? = null,
    val message: String? = null,
)

sealed interface ApiResult<out T> {
    data class Success<T>(val data: T) : ApiResult<T>
    data class Failure(val message: String, val statusCode: Int? = null) : ApiResult<Nothing>
}

class ApiHttpResponse(
    val statusCode: Int,
    val body: ByteArray,
) {
    val isSuccess: Boolean get() = statusCode in 200..299

    fun text(): String = body.toString(Charsets.UTF_8)
}

class ApiClient(
    baseUrl: String = AppSecrets.DEFAULT_API_BASE_URL,
    private val secretProvider: () -> ByteArray = { AppSecrets.revealAppSecret() },
    private val json: Json = DefaultJson,
) {
    private val normalizedBaseUrl = baseUrl.trimEnd('/')
    private val authToken = AtomicReference<String?>(null)
    private val unauthorizedHandler = AtomicReference<(() -> Unit)?>(null)

    private val client = OkHttpClient.Builder()
        .connectTimeout(15, TimeUnit.SECONDS)
        .readTimeout(30, TimeUnit.SECONDS)
        .writeTimeout(30, TimeUnit.SECONDS)
        .build()

    fun setToken(token: String?) {
        authToken.set(token?.takeIf { it.isNotBlank() })
    }

    fun getToken(): String? = authToken.get()

    fun clearToken() {
        authToken.set(null)
    }

    fun setOnUnauthorized(handler: (() -> Unit)?) {
        unauthorizedHandler.set(handler)
    }

    fun JsonParser(): Json = json

    suspend fun get(path: String): ApiHttpResponse = execute("GET", path, ByteArray(0), hasBody = false)

    suspend fun delete(path: String): ApiHttpResponse = execute("DELETE", path, ByteArray(0), hasBody = false)

    suspend inline fun <reified T> postJson(path: String, payload: T): ApiHttpResponse {
        val bytes = JsonParser().encodeToString(payload).toByteArray(Charsets.UTF_8)
        return execute("POST", path, bytes, hasBody = true)
    }

    suspend inline fun <reified T> patchJson(path: String, payload: T): ApiHttpResponse {
        val bytes = JsonParser().encodeToString(payload).toByteArray(Charsets.UTF_8)
        return execute("PATCH", path, bytes, hasBody = true)
    }

    suspend fun execute(
        method: String,
        path: String,
        bodyBytes: ByteArray,
        hasBody: Boolean,
    ): ApiHttpResponse = withContext(Dispatchers.IO) {
        val normalizedPath = if (path.startsWith('/')) path else "/$path"
        val url = "$normalizedBaseUrl$normalizedPath"
        val timestamp = (System.currentTimeMillis() / 1000L).toString()
        val nonce = UUID.randomUUID().toString()

        val secret = secretProvider()
        val signature = try {
            HmacSigner.computeSignature(
                secret = secret,
                method = method,
                pathAndQuery = normalizedPath,
                timestamp = timestamp,
                nonce = nonce,
                body = bodyBytes,
            )
        } finally {
            secret.fill(0)
        }

        val requestBuilder = Request.Builder()
            .url(url)
            .header(HmacSigner.TIMESTAMP_HEADER, timestamp)
            .header(HmacSigner.NONCE_HEADER, nonce)
            .header(HmacSigner.SIGNATURE_HEADER, signature)

        val token = authToken.get()
        if (!token.isNullOrBlank()) {
            requestBuilder.header("Authorization", "Bearer $token")
        }

        val reqBody = if (hasBody) {
            bodyBytes.toRequestBody("application/json; charset=utf-8".toMediaType())
        } else if (method == "POST" || method == "PATCH") {
            ByteArray(0).toRequestBody("application/json; charset=utf-8".toMediaType())
        } else {
            null
        }

        requestBuilder.method(method, reqBody)

        val response = client.newCall(requestBuilder.build()).execute()
        response.use { res ->
            val bytes = res.body?.bytes() ?: ByteArray(0)
            if (res.code == 401 && !token.isNullOrBlank()) {
                unauthorizedHandler.get()?.invoke()
            }
            ApiHttpResponse(statusCode = res.code, body = bytes)
        }
    }

    fun extractError(res: ApiHttpResponse, fallback: String): String {
        val raw = res.text()
        if (raw.isNotBlank()) {
            try {
                val parsed = json.decodeFromString<ApiErrorBody>(raw)
                parsed.error?.trim()?.takeIf { it.isNotEmpty() }?.let { return it }
                parsed.message?.trim()?.takeIf { it.isNotEmpty() }?.let { return it }
            } catch (_: Exception) {
            }
        }
        return "$fallback (HTTP ${res.statusCode})"
    }

    inline fun <reified T> decodeOrError(
        res: ApiHttpResponse,
        fallbackError: String,
    ): ApiResult<T> {
        if (!res.isSuccess) {
            return ApiResult.Failure(extractError(res, fallbackError), res.statusCode)
        }
        return try {
            val decoded = JsonParser().decodeFromString<T>(res.text())
            ApiResult.Success(decoded)
        } catch (e: Exception) {
            ApiResult.Failure("Respuesta inválida del servidor: ${e.message ?: "JSON"}", res.statusCode)
        }
    }

    companion object {
        val DefaultJson = Json {
            ignoreUnknownKeys = true
            isLenient = true
            encodeDefaults = true
            explicitNulls = false
        }

        fun formatConnectionError(err: Throwable): String {
            return when (err) {
                is IOException -> "Error de conexión: ${err.message ?: "no se pudo contactar al servidor"}"
                else -> "Error inesperado: ${err.message ?: err.javaClass.simpleName}"
            }
        }
    }
}
