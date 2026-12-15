package dev.moicr.bodoque.ui.screens.login

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.moicr.bodoque.AppContainer
import dev.moicr.bodoque.data.api.ApiResult
import dev.moicr.bodoque.data.store.NotificationType
import kotlinx.coroutines.launch

class LoginViewModel(
    private val container: AppContainer,
) : ViewModel() {
    var identifier by mutableStateOf("")
        private set
    var password by mutableStateOf("")
        private set
    var loading by mutableStateOf(false)
        private set

    fun onIdentifierChange(value: String) {
        identifier = value
    }

    fun onPasswordChange(value: String) {
        password = value
    }

    fun toggleTheme() {
        viewModelScope.launch {
            container.sessionStore.toggleDarkMode()
        }
    }

    fun submit() {
        if (loading) return
        val idTrimmed = identifier.trim()
        if (idTrimmed.isEmpty() || password.isEmpty()) {
            container.notificationStore.send(
                NotificationType.Warning,
                "Campos requeridos",
                "Ingresa tu usuario o correo y tu contraseña.",
            )
            return
        }

        loading = true
        viewModelScope.launch {
            when (val res = container.authApi.login(idTrimmed, password)) {
                is ApiResult.Success -> {
                    loading = false
                    container.onLoginSuccess(res.data.token, res.data.user)
                }
                is ApiResult.Failure -> {
                    loading = false
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo iniciar sesión",
                        res.message,
                    )
                }
            }
        }
    }
}
