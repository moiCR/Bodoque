package dev.moicr.bodoque.data.api

import kotlinx.serialization.Serializable

@Serializable
data class AuthUser(
    val id: String,
    val email: String,
    val username: String,
    val name: String? = null,
    val lastname: String? = null,
    val role: String,
) {
    fun displayName(): String {
        val first = name?.trim().orEmpty()
        val last = lastname?.trim().orEmpty()
        return when {
            first.isNotEmpty() && last.isNotEmpty() -> "$first $last"
            first.isNotEmpty() -> first
            else -> username
        }
    }
}

@Serializable
data class LoginRequest(
    val identifier: String,
    val password: String,
)

@Serializable
data class LoginResponse(
    val token: String,
    val user: AuthUser,
)

@Serializable
data class MeResponse(
    val user: AuthUser,
)

class AuthApi(private val api: ApiClient) {
    suspend fun login(identifier: String, password: String): ApiResult<LoginResponse> {
        return try {
            val res = api.postJson(
                "/auth/login",
                LoginRequest(identifier = identifier.trim(), password = password),
            )
            api.decodeOrError<LoginResponse>(res, "Credenciales inválidas")
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun me(): ApiResult<AuthUser> {
        return try {
            val res = api.get("/auth/me")
            when (val decoded = api.decodeOrError<MeResponse>(res, "Sesión expirada")) {
                is ApiResult.Success -> ApiResult.Success(decoded.data.user)
                is ApiResult.Failure -> decoded
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }
}
