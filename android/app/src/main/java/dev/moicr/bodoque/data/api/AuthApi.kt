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
data class ManagedUser(
    val id: String,
    val email: String,
    val username: String,
    val name: String? = null,
    val lastname: String? = null,
    val role: String,
    val isActive: Boolean = true,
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

    fun initials(): String {
        val parts = displayName().trim().split(Regex("\\s+")).filter { it.isNotEmpty() }
        return when {
            parts.isEmpty() -> "US"
            parts.size == 1 -> parts[0].take(2).uppercase()
            else -> "${parts.first().first().uppercaseChar()}${parts.last().first().uppercaseChar()}"
        }
    }

    fun toAuthUser(): AuthUser = AuthUser(
        id = id,
        email = email,
        username = username,
        name = name,
        lastname = lastname,
        role = role,
    )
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

@Serializable
data class ManagedUserResponse(
    val user: ManagedUser,
)

@Serializable
data class ManagedUsersResponse(
    val users: List<ManagedUser>,
)

@Serializable
data class UpdateProfileRequest(
    val email: String,
    val username: String,
    val name: String? = null,
    val lastname: String? = null,
    val currentPassword: String? = null,
    val newPassword: String? = null,
)

@Serializable
data class CreateUserRequest(
    val email: String,
    val username: String,
    val password: String,
    val name: String? = null,
    val lastname: String? = null,
    val role: String = "staff",
)

@Serializable
data class UpdateUserRequest(
    val email: String,
    val username: String,
    val name: String? = null,
    val lastname: String? = null,
    val role: String,
    val isActive: Boolean,
    val password: String? = null,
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

    suspend fun updateMyProfile(payload: UpdateProfileRequest): ApiResult<AuthUser> {
        return try {
            val res = api.patchJson("/auth/me", payload)
            when (val decoded = api.decodeOrError<MeResponse>(res, "No se pudo actualizar el perfil")) {
                is ApiResult.Success -> ApiResult.Success(decoded.data.user)
                is ApiResult.Failure -> decoded
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun listUsers(): ApiResult<List<ManagedUser>> {
        return try {
            val res = api.get("/auth/users")
            when (val decoded = api.decodeOrError<ManagedUsersResponse>(res, "No se pudieron cargar los usuarios")) {
                is ApiResult.Success -> ApiResult.Success(decoded.data.users)
                is ApiResult.Failure -> decoded
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun createUser(payload: CreateUserRequest): ApiResult<ManagedUser> {
        return try {
            val res = api.postJson("/auth/users", payload)
            when (val decoded = api.decodeOrError<ManagedUserResponse>(res, "No se pudo crear el usuario")) {
                is ApiResult.Success -> ApiResult.Success(decoded.data.user)
                is ApiResult.Failure -> decoded
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun updateUser(userId: String, payload: UpdateUserRequest): ApiResult<ManagedUser> {
        return try {
            val res = api.patchJson("/auth/users/$userId", payload)
            when (val decoded = api.decodeOrError<ManagedUserResponse>(res, "No se pudo actualizar el usuario")) {
                is ApiResult.Success -> ApiResult.Success(decoded.data.user)
                is ApiResult.Failure -> decoded
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }
}
