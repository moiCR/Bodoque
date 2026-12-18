package dev.moicr.bodoque.ui.screens.home

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.moicr.bodoque.AppContainer
import dev.moicr.bodoque.data.api.ApiResult
import dev.moicr.bodoque.data.store.DashboardStoreState
import dev.moicr.bodoque.data.store.NotificationType
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

class HomeViewModel(
    private val container: AppContainer,
) : ViewModel() {
    val dashboardState: StateFlow<DashboardStoreState> =
        container.dashboardStore.state.stateIn(
            scope = viewModelScope,
            started = SharingStarted.Eagerly,
            initialValue = container.dashboardStore.state.value,
        )

    var loading by mutableStateOf(!container.dashboardStore.state.value.isFresh)
        private set
    var refreshing by mutableStateOf(false)
        private set
    var error by mutableStateOf<String?>(null)
        private set

    private var activeFetch = false

    init {
        refreshIfStale()
    }

    fun refreshIfStale() {
        if (container.dashboardStore.state.value.isFresh || activeFetch) return
        fetch(forceRefresh = true, isManual = false)
    }

    fun refresh() {
        if (activeFetch) return
        fetch(forceRefresh = true, isManual = true)
    }

    private fun fetch(forceRefresh: Boolean, isManual: Boolean) {
        activeFetch = true
        viewModelScope.launch {
            if (isManual) refreshing = true else loading = true
            error = null
            when (val res = container.dashboardStore.load(forceRefresh = forceRefresh)) {
                is ApiResult.Success -> error = null
                is ApiResult.Failure -> {
                    if (!dashboardState.value.loaded) {
                        error = res.message
                    }
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo actualizar Inicio",
                        res.message,
                    )
                }
            }
            loading = false
            refreshing = false
            activeFetch = false
        }
    }
}
