package dev.moicr.bodoque.data.store

import dev.moicr.bodoque.data.api.ApiResult
import dev.moicr.bodoque.data.api.AuthApi
import dev.moicr.bodoque.data.api.ManagedUser
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update

data class UserStoreState(
    val users: List<ManagedUser> = emptyList(),
    val loaded: Boolean = false,
)

class UserStore(
    private val loader: suspend () -> ApiResult<List<ManagedUser>>,
) {
    constructor(authApi: AuthApi) : this(loader = { authApi.listUsers() })

    private val _state = MutableStateFlow(UserStoreState())
    val state: StateFlow<UserStoreState> = _state.asStateFlow()

    suspend fun load(forceRefresh: Boolean = false): ApiResult<List<ManagedUser>> {
        val current = _state.value
        if (!forceRefresh && current.loaded) {
            return ApiResult.Success(current.users)
        }
        return when (val res = loader()) {
            is ApiResult.Success -> {
                _state.value = UserStoreState(users = res.data, loaded = true)
                res
            }
            is ApiResult.Failure -> res
        }
    }

    fun upsert(user: ManagedUser) {
        _state.update { current ->
            val idx = current.users.indexOfFirst { it.id == user.id }
            val next = if (idx >= 0) {
                current.users.toMutableList().apply { set(idx, user) }
            } else {
                listOf(user) + current.users
            }
            current.copy(users = next)
        }
    }

    fun clear() {
        _state.value = UserStoreState()
    }
}
