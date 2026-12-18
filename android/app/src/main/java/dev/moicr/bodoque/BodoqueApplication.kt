package dev.moicr.bodoque

import android.app.Application
import dev.moicr.bodoque.data.api.ApiClient
import dev.moicr.bodoque.data.api.ApiResult
import dev.moicr.bodoque.data.api.AuthApi
import dev.moicr.bodoque.data.api.AuthUser
import dev.moicr.bodoque.data.api.BillingApi
import dev.moicr.bodoque.data.api.CustomersApi
import dev.moicr.bodoque.data.api.DashboardApi
import dev.moicr.bodoque.data.api.InvoicesApi
import dev.moicr.bodoque.data.api.ProductsApi
import dev.moicr.bodoque.data.auth.SessionStore
import dev.moicr.bodoque.data.location.LocationHelper
import dev.moicr.bodoque.data.pdf.PdfHelper
import dev.moicr.bodoque.data.store.CustomerStore
import dev.moicr.bodoque.data.store.DashboardStore
import dev.moicr.bodoque.data.store.InvoiceStore
import dev.moicr.bodoque.data.store.NotificationStore
import dev.moicr.bodoque.data.store.NotificationType
import dev.moicr.bodoque.data.store.ProductStore
import dev.moicr.bodoque.data.store.UserStore
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch

sealed interface AuthState {
    data object Restoring : AuthState
    data object Unauthenticated : AuthState
    data class Authenticated(val user: AuthUser, val sessionGeneration: Long) : AuthState
}

class AppContainer(application: Application) {
    val appScope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    val apiClient = ApiClient()
    val sessionStore = SessionStore(application)
    val authApi = AuthApi(apiClient)
    val customersApi = CustomersApi(apiClient)
    val billingApi = BillingApi(apiClient)
    val dashboardApi = DashboardApi(apiClient)
    val productsApi = ProductsApi(apiClient)
    val invoicesApi = InvoicesApi(apiClient)

    val customerStore = CustomerStore(customersApi, billingApi)
    val dashboardStore = DashboardStore(dashboardApi)
    val productStore = ProductStore(productsApi)
    val invoiceStore = InvoiceStore(invoicesApi)
    val userStore = UserStore(authApi)
    val notificationStore = NotificationStore()
    val pdfHelper = PdfHelper(application)
    val locationHelper = LocationHelper(application)

    private var sessionCounter = 0L
    private val _authState = MutableStateFlow<AuthState>(AuthState.Restoring)
    val authState: StateFlow<AuthState> = _authState.asStateFlow()

    init {
        apiClient.setOnUnauthorized {
            appScope.launch {
                handleExpiredSession()
            }
        }
        restoreSessionOnBoot()
    }

    private fun restoreSessionOnBoot() {
        appScope.launch {
            val stored = sessionStore.loadSession()
            if (stored == null) {
                _authState.value = AuthState.Unauthenticated
                return@launch
            }

            apiClient.setToken(stored.token)
            sessionCounter += 1L
            _authState.value = AuthState.Authenticated(stored.user, sessionCounter)

            when (val meResult = authApi.me()) {
                is ApiResult.Success -> {
                    sessionStore.updateUser(meResult.data)
                    val currentGen = (_authState.value as? AuthState.Authenticated)?.sessionGeneration
                        ?: sessionCounter
                    _authState.value = AuthState.Authenticated(meResult.data, currentGen)
                }
                is ApiResult.Failure -> {
                    if (meResult.statusCode == 401) {
                        handleExpiredSession()
                    }
                }
            }
        }
    }

    suspend fun onLoginSuccess(token: String, user: AuthUser) {
        clearAllCaches()
        apiClient.setToken(token)
        sessionStore.saveSession(token, user)
        sessionCounter += 1L
        _authState.value = AuthState.Authenticated(user, sessionCounter)
        notificationStore.send(
            NotificationType.Success,
            "Sesión iniciada",
            "Bienvenido, ${user.displayName()}",
        )
    }

    suspend fun logout(notify: Boolean = true) {
        apiClient.clearToken()
        sessionStore.clearSession()
        clearAllCaches()
        _authState.value = AuthState.Unauthenticated
        if (notify) {
            notificationStore.send(
                NotificationType.Info,
                "Sesión cerrada",
                "Tus datos en memoria fueron limpiados.",
            )
        }
    }

    private suspend fun handleExpiredSession() {
        if (_authState.value is AuthState.Unauthenticated) return
        apiClient.clearToken()
        sessionStore.clearSession()
        clearAllCaches()
        _authState.value = AuthState.Unauthenticated
        notificationStore.send(
            NotificationType.Warning,
            "Sesión expirada",
            "Por favor vuelve a iniciar sesión.",
        )
    }

    suspend fun updateAuthenticatedUser(user: AuthUser) {
        sessionStore.updateUser(user)
        val current = _authState.value as? AuthState.Authenticated ?: return
        _authState.value = current.copy(user = user)
    }

    private fun clearAllCaches() {
        customerStore.clear()
        dashboardStore.clear()
        productStore.clear()
        invoiceStore.clear()
        userStore.clear()
    }
}

class BodoqueApplication : Application() {
    lateinit var container: AppContainer
        private set

    override fun onCreate() {
        super.onCreate()
        container = AppContainer(this)
    }
}
