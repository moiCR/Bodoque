package dev.moicr.bodoque.data.store

import dev.moicr.bodoque.data.api.ApiResult
import dev.moicr.bodoque.data.api.DashboardApi
import dev.moicr.bodoque.data.api.DashboardResponse
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update

data class DashboardStoreState(
    val data: DashboardResponse = DashboardResponse(),
    val loaded: Boolean = false,
    val stale: Boolean = false,
) {
    val isFresh: Boolean
        get() = loaded && !stale
}

class DashboardStore(
    private val loader: suspend () -> ApiResult<DashboardResponse>,
) {
    constructor(dashboardApi: DashboardApi) : this(loader = { dashboardApi.fetchDashboard() })

    private val _state = MutableStateFlow(DashboardStoreState())
    val state: StateFlow<DashboardStoreState> = _state.asStateFlow()

    suspend fun load(forceRefresh: Boolean = false): ApiResult<DashboardStoreState> {
        val current = _state.value
        if (!forceRefresh && current.isFresh) {
            return ApiResult.Success(current)
        }

        return when (val res = loader()) {
            is ApiResult.Success -> {
                val next = DashboardStoreState(
                    data = res.data,
                    loaded = true,
                    stale = false,
                )
                _state.value = next
                ApiResult.Success(next)
            }
            is ApiResult.Failure -> res
        }
    }

    fun invalidate() {
        _state.update { current ->
            if (current.stale) current else current.copy(stale = true)
        }
    }

    fun clear() {
        _state.value = DashboardStoreState()
    }
}
