package dev.moicr.bodoque.ui.screens.settings

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.moicr.bodoque.AppContainer
import dev.moicr.bodoque.data.api.ApiResult
import dev.moicr.bodoque.data.api.AuthUser
import dev.moicr.bodoque.data.api.CreateUserRequest
import dev.moicr.bodoque.data.api.ManagedUser
import dev.moicr.bodoque.data.api.UpdateProfileRequest
import dev.moicr.bodoque.data.api.UpdateUserRequest
import dev.moicr.bodoque.data.store.NotificationType
import dev.moicr.bodoque.data.store.UserStoreState
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

enum class SettingsView {
    Menu,
    Profile,
    Users,
    UserForm,
}

data class ProfileFormState(
    val name: String = "",
    val lastname: String = "",
    val username: String = "",
    val email: String = "",
    val currentPassword: String = "",
    val newPassword: String = "",
    val saving: Boolean = false,
)

data class AdminUserFormState(
    val editingId: String? = null,
    val name: String = "",
    val lastname: String = "",
    val username: String = "",
    val email: String = "",
    val password: String = "",
    val role: String = "staff",
    val isActive: Boolean = true,
    val saving: Boolean = false,
)

class SettingsViewModel(
    private val container: AppContainer,
) : ViewModel() {
    val usersState: StateFlow<UserStoreState> =
        container.userStore.state.stateIn(
            scope = viewModelScope,
            started = SharingStarted.Eagerly,
            initialValue = container.userStore.state.value,
        )

    var view by mutableStateOf(SettingsView.Menu)
        private set
    var profileForm by mutableStateOf(ProfileFormState())
        private set
    var userForm by mutableStateOf(AdminUserFormState())
        private set
    var usersLoading by mutableStateOf(false)
        private set
    var usersError by mutableStateOf<String?>(null)
        private set

    fun openMenu() {
        view = SettingsView.Menu
    }

    fun reset() {
        view = SettingsView.Menu
        profileForm = ProfileFormState()
        userForm = AdminUserFormState()
        usersLoading = false
        usersError = null
    }

    fun goBack(onDismiss: () -> Unit) {
        when (view) {
            SettingsView.UserForm -> view = SettingsView.Users
            SettingsView.Profile, SettingsView.Users -> view = SettingsView.Menu
            SettingsView.Menu -> onDismiss()
        }
    }

    fun openProfile(user: AuthUser) {
        profileForm = ProfileFormState(
            name = user.name.orEmpty(),
            lastname = user.lastname.orEmpty(),
            username = user.username,
            email = user.email,
        )
        view = SettingsView.Profile
    }

    fun updateProfileForm(transform: (ProfileFormState) -> ProfileFormState) {
        profileForm = transform(profileForm)
    }

    fun saveProfile() {
        val form = profileForm
        if (form.saving) return
        val username = form.username.trim()
        val email = form.email.trim()
        val currentPassword = form.currentPassword.trim().takeIf { it.isNotEmpty() }
        val newPassword = form.newPassword.trim().takeIf { it.isNotEmpty() }

        if (username.length < 3) {
            container.notificationStore.send(
                NotificationType.Error,
                "Usuario inválido",
                "Debe tener al menos 3 caracteres",
            )
            return
        }
        if (!email.contains("@") || !email.contains(".")) {
            container.notificationStore.send(
                NotificationType.Error,
                "Correo inválido",
                "Ingresa un correo electrónico válido",
            )
            return
        }
        if (newPassword != null) {
            if (newPassword.length < 8) {
                container.notificationStore.send(
                    NotificationType.Error,
                    "Contraseña muy corta",
                    "Debe tener al menos 8 caracteres",
                )
                return
            }
            if (currentPassword == null) {
                container.notificationStore.send(
                    NotificationType.Error,
                    "Contraseña actual requerida",
                    "Ingresa tu contraseña actual para cambiarla",
                )
                return
            }
        }

        profileForm = form.copy(saving = true)
        viewModelScope.launch {
            val payload = UpdateProfileRequest(
                email = email,
                username = username,
                name = form.name.trim().takeIf { it.isNotEmpty() },
                lastname = form.lastname.trim().takeIf { it.isNotEmpty() },
                currentPassword = currentPassword,
                newPassword = newPassword,
            )
            when (val res = container.authApi.updateMyProfile(payload)) {
                is ApiResult.Success -> {
                    container.updateAuthenticatedUser(res.data)
                    if (container.userStore.state.value.loaded) {
                        container.userStore.upsert(
                            ManagedUser(
                                id = res.data.id,
                                email = res.data.email,
                                username = res.data.username,
                                name = res.data.name,
                                lastname = res.data.lastname,
                                role = res.data.role,
                                isActive = true,
                            ),
                        )
                    }
                    profileForm = profileForm.copy(
                        currentPassword = "",
                        newPassword = "",
                        saving = false,
                    )
                    view = SettingsView.Menu
                    container.notificationStore.send(
                        NotificationType.Success,
                        "Perfil actualizado",
                        "Tus datos fueron guardados correctamente",
                    )
                }
                is ApiResult.Failure -> {
                    profileForm = profileForm.copy(saving = false)
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo actualizar el perfil",
                        res.message,
                    )
                }
            }
        }
    }

    fun openUsers(currentUser: AuthUser) {
        if (currentUser.role != "admin") return
        view = SettingsView.Users
        if (!container.userStore.state.value.loaded && !usersLoading) {
            fetchUsers(forceRefresh = false, currentUser = currentUser)
        }
    }

    fun refreshUsers(currentUser: AuthUser) {
        if (currentUser.role != "admin" || usersLoading) return
        fetchUsers(forceRefresh = true, currentUser = currentUser)
    }

    private fun fetchUsers(forceRefresh: Boolean, currentUser: AuthUser) {
        if (currentUser.role != "admin") return
        usersLoading = true
        usersError = null
        viewModelScope.launch {
            when (val res = container.userStore.load(forceRefresh = forceRefresh)) {
                is ApiResult.Success -> usersError = null
                is ApiResult.Failure -> {
                    usersError = res.message
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudieron cargar los usuarios",
                        res.message,
                    )
                }
            }
            usersLoading = false
        }
    }

    fun openUserForm(editing: ManagedUser?, currentUser: AuthUser) {
        if (currentUser.role != "admin") return
        userForm = if (editing != null) {
            AdminUserFormState(
                editingId = editing.id,
                name = editing.name.orEmpty(),
                lastname = editing.lastname.orEmpty(),
                username = editing.username,
                email = editing.email,
                role = if (editing.role == "admin") "admin" else "staff",
                isActive = editing.isActive,
            )
        } else {
            AdminUserFormState()
        }
        view = SettingsView.UserForm
    }

    fun updateUserForm(transform: (AdminUserFormState) -> AdminUserFormState) {
        userForm = transform(userForm)
    }

    fun saveUser(currentUser: AuthUser) {
        if (currentUser.role != "admin") return
        val form = userForm
        if (form.saving) return
        val username = form.username.trim()
        val email = form.email.trim()
        val password = form.password.trim().takeIf { it.isNotEmpty() }

        if (username.length < 3) {
            container.notificationStore.send(
                NotificationType.Error,
                "Usuario inválido",
                "Debe tener al menos 3 caracteres",
            )
            return
        }
        if (!email.contains("@") || !email.contains(".")) {
            container.notificationStore.send(
                NotificationType.Error,
                "Correo inválido",
                "Ingresa un correo electrónico válido",
            )
            return
        }
        if (form.editingId == null && (password == null || password.length < 8)) {
            container.notificationStore.send(
                NotificationType.Error,
                "Contraseña inválida",
                "Debe tener al menos 8 caracteres",
            )
            return
        }
        if (form.editingId != null && password != null && password.length < 8) {
            container.notificationStore.send(
                NotificationType.Error,
                "Contraseña muy corta",
                "Debe tener al menos 8 caracteres",
            )
            return
        }

        userForm = form.copy(saving = true)
        viewModelScope.launch {
            val result = if (form.editingId != null) {
                container.authApi.updateUser(
                    userId = form.editingId,
                    payload = UpdateUserRequest(
                        email = email,
                        username = username,
                        name = form.name.trim().takeIf { it.isNotEmpty() },
                        lastname = form.lastname.trim().takeIf { it.isNotEmpty() },
                        role = form.role,
                        isActive = form.isActive,
                        password = password,
                    ),
                )
            } else {
                container.authApi.createUser(
                    CreateUserRequest(
                        email = email,
                        username = username,
                        password = password.orEmpty(),
                        name = form.name.trim().takeIf { it.isNotEmpty() },
                        lastname = form.lastname.trim().takeIf { it.isNotEmpty() },
                        role = form.role,
                    ),
                )
            }

            when (result) {
                is ApiResult.Success -> {
                    val saved = result.data
                    container.userStore.upsert(saved)
                    if (saved.id == currentUser.id) {
                        container.updateAuthenticatedUser(saved.toAuthUser())
                    }
                    userForm = AdminUserFormState()
                    view = SettingsView.Users
                    container.notificationStore.send(
                        NotificationType.Success,
                        if (form.editingId != null) "Usuario actualizado" else "Usuario creado",
                        saved.displayName(),
                    )
                }
                is ApiResult.Failure -> {
                    userForm = userForm.copy(saving = false)
                    container.notificationStore.send(
                        NotificationType.Error,
                        "No se pudo guardar el usuario",
                        result.message,
                    )
                }
            }
        }
    }
}
