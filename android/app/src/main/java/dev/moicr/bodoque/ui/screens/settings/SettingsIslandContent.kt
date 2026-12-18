package dev.moicr.bodoque.ui.screens.settings

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.moicr.bodoque.R
import dev.moicr.bodoque.data.api.AuthUser
import dev.moicr.bodoque.data.api.ManagedUser
import dev.moicr.bodoque.ui.components.BodoqueBadge
import dev.moicr.bodoque.ui.components.BodoquePrimaryButton
import dev.moicr.bodoque.ui.components.BodoqueSecondaryButton
import dev.moicr.bodoque.ui.components.BodoqueSkeletonBar
import dev.moicr.bodoque.ui.components.IntegratedField
import dev.moicr.bodoque.ui.theme.BodoqueTheme

@Composable
fun SettingsIslandContent(
    user: AuthUser,
    isDark: Boolean,
    viewModel: SettingsViewModel,
    onToggleTheme: (Boolean) -> Unit,
    onLogout: () -> Unit,
    onDismiss: () -> Unit,
) {
    val usersState by viewModel.usersState.collectAsStateWithLifecycle()

    AnimatedContent(
        targetState = viewModel.view,
        transitionSpec = {
            val forward = targetState.ordinal >= initialState.ordinal
            val enter = fadeIn(tween(180, delayMillis = 40)) +
                slideInHorizontally(tween(220)) { if (forward) it / 6 else -it / 6 }
            val exit = fadeOut(tween(120)) +
                slideOutHorizontally(tween(160)) { if (forward) -it / 6 else it / 6 }
            enter.togetherWith(exit)
        },
        label = "settings_island_view",
        modifier = Modifier.fillMaxSize(),
    ) { currentView ->
        when (currentView) {
            SettingsView.Menu -> SettingsMenuView(
                user = user,
                isDark = isDark,
                onToggleTheme = onToggleTheme,
                onEditProfile = { viewModel.openProfile(user) },
                onManageUsers = { viewModel.openUsers(user) },
                onLogout = {
                    onDismiss()
                    onLogout()
                },
                onClose = onDismiss,
            )
            SettingsView.Profile -> SettingsProfileView(
                form = viewModel.profileForm,
                onChange = viewModel::updateProfileForm,
                onSave = viewModel::saveProfile,
                onBack = { viewModel.goBack(onDismiss) },
                onClose = onDismiss,
            )
            SettingsView.Users -> SettingsUsersView(
                currentUser = user,
                users = usersState.users,
                loaded = usersState.loaded,
                loading = viewModel.usersLoading,
                error = viewModel.usersError,
                onRefresh = { viewModel.refreshUsers(user) },
                onCreate = { viewModel.openUserForm(null, user) },
                onEdit = { target -> viewModel.openUserForm(target, user) },
                onBack = { viewModel.goBack(onDismiss) },
                onClose = onDismiss,
            )
            SettingsView.UserForm -> SettingsUserFormView(
                currentUser = user,
                form = viewModel.userForm,
                onChange = viewModel::updateUserForm,
                onSave = { viewModel.saveUser(user) },
                onBack = { viewModel.goBack(onDismiss) },
                onClose = onDismiss,
            )
        }
    }
}

@Composable
private fun IslandHeader(
    title: String,
    subtitle: String,
    onBack: (() -> Unit)? = null,
    onClose: () -> Unit,
    actions: @Composable () -> Unit = {},
) {
    val colors = BodoqueTheme.colors
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Row(
            modifier = Modifier.weight(1f),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            if (onBack != null) {
                SmallCircleIconButton(
                    iconRes = R.drawable.ic_arrow_left,
                    contentDescription = "Volver",
                    onClick = onBack,
                )
            }
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = title,
                    style = MaterialTheme.typography.titleMedium,
                    fontWeight = FontWeight.SemiBold,
                    color = colors.titleForeground,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Text(
                    text = subtitle,
                    style = MaterialTheme.typography.bodySmall,
                    color = colors.mutedForeground,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            actions()
            SmallCircleIconButton(
                iconRes = R.drawable.ic_close,
                contentDescription = "Cerrar ajustes",
                onClick = onClose,
            )
        }
    }
}

@Composable
private fun SmallCircleIconButton(
    iconRes: Int,
    contentDescription: String,
    onClick: () -> Unit,
    enabled: Boolean = true,
) {
    val colors = BodoqueTheme.colors
    Box(
        modifier = Modifier
            .size(32.dp)
            .clip(CircleShape)
            .background(colors.muted.copy(alpha = 0.6f))
            .clickable(enabled = enabled, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Icon(
            painter = painterResource(iconRes),
            contentDescription = contentDescription,
            tint = colors.titleForeground,
            modifier = Modifier.size(15.dp),
        )
    }
}

@Composable
private fun SettingsMenuView(
    user: AuthUser,
    isDark: Boolean,
    onToggleTheme: (Boolean) -> Unit,
    onEditProfile: () -> Unit,
    onManageUsers: () -> Unit,
    onLogout: () -> Unit,
    onClose: () -> Unit,
) {
    val colors = BodoqueTheme.colors
    val isAdmin = user.role == "admin"

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(18.dp),
        verticalArrangement = Arrangement.SpaceBetween,
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            IslandHeader(
                title = "Ajustes",
                subtitle = "Cuenta, tema y acceso",
                onClose = onClose,
            )

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(16.dp))
                    .background(colors.muted.copy(alpha = 0.45f))
                    .border(1.dp, colors.border.copy(alpha = 0.5f), RoundedCornerShape(16.dp))
                    .padding(12.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Box(
                    modifier = Modifier
                        .size(38.dp)
                        .clip(RoundedCornerShape(12.dp))
                        .background(colors.primary.copy(alpha = 0.22f)),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        painter = painterResource(R.drawable.ic_user),
                        contentDescription = null,
                        tint = colors.accent,
                        modifier = Modifier.size(18.dp),
                    )
                }
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = user.displayName(),
                        style = MaterialTheme.typography.titleSmall,
                        color = colors.titleForeground,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Text(
                        text = user.email,
                        style = MaterialTheme.typography.bodySmall,
                        color = colors.mutedForeground,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                BodoqueBadge(
                    text = user.role.uppercase(),
                    textColor = colors.accent,
                    backgroundColor = colors.accent.copy(alpha = 0.14f),
                )
            }

            SettingsMenuRow(
                iconRes = if (isDark) R.drawable.ic_moon else R.drawable.ic_sun,
                iconTint = colors.accent,
                title = "Modo oscuro",
                subtitle = if (isDark) "Tema oscuro activo" else "Tema claro activo",
                onClick = { onToggleTheme(!isDark) },
                trailing = {
                    Switch(
                        checked = isDark,
                        onCheckedChange = onToggleTheme,
                        colors = SwitchDefaults.colors(
                            checkedThumbColor = colors.primaryForeground,
                            checkedTrackColor = colors.primary,
                            uncheckedThumbColor = colors.mutedForeground,
                            uncheckedTrackColor = colors.muted,
                        ),
                    )
                },
            )

            SettingsMenuRow(
                iconRes = R.drawable.ic_pencil,
                iconTint = colors.accent,
                title = "Editar perfil",
                subtitle = "Nombre, correo, usuario y contraseña",
                onClick = onEditProfile,
                trailing = {
                    Icon(
                        painter = painterResource(R.drawable.ic_chevron_right),
                        contentDescription = null,
                        tint = colors.mutedForeground,
                        modifier = Modifier.size(16.dp),
                    )
                },
            )

            if (isAdmin) {
                SettingsMenuRow(
                    iconRes = R.drawable.ic_user,
                    iconTint = colors.warning,
                    title = "Gestionar usuarios",
                    subtitle = "Crear, editar roles y desactivar cuentas",
                    onClick = onManageUsers,
                    trailing = {
                        Icon(
                            painter = painterResource(R.drawable.ic_chevron_right),
                            contentDescription = null,
                            tint = colors.mutedForeground,
                            modifier = Modifier.size(16.dp),
                        )
                    },
                )
            }
        }

        BodoqueSecondaryButton(
            text = "Cerrar sesión",
            onClick = onLogout,
            danger = true,
            modifier = Modifier.fillMaxWidth(),
        )
    }
}

@Composable
private fun SettingsMenuRow(
    iconRes: Int,
    iconTint: Color,
    title: String,
    subtitle: String,
    onClick: () -> Unit,
    trailing: @Composable () -> Unit,
) {
    val colors = BodoqueTheme.colors
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(16.dp))
            .border(1.dp, colors.border.copy(alpha = 0.45f), RoundedCornerShape(16.dp))
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Box(
            modifier = Modifier
                .size(34.dp)
                .clip(RoundedCornerShape(11.dp))
                .background(iconTint.copy(alpha = 0.14f)),
            contentAlignment = Alignment.Center,
        ) {
            Icon(
                painter = painterResource(iconRes),
                contentDescription = null,
                tint = iconTint,
                modifier = Modifier.size(16.dp),
            )
        }
        Column(modifier = Modifier.weight(1f)) {
            Text(
                text = title,
                style = MaterialTheme.typography.titleSmall,
                color = colors.titleForeground,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Text(
                text = subtitle,
                style = MaterialTheme.typography.bodySmall,
                color = colors.mutedForeground,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        trailing()
    }
}

@Composable
private fun SettingsProfileView(
    form: ProfileFormState,
    onChange: ((ProfileFormState) -> ProfileFormState) -> Unit,
    onSave: () -> Unit,
    onBack: () -> Unit,
    onClose: () -> Unit,
) {
    val colors = BodoqueTheme.colors
    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(18.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        IslandHeader(
            title = "Editar perfil",
            subtitle = "Actualiza tu cuenta y contraseña",
            onBack = onBack,
            onClose = onClose,
        )

        Column(
            modifier = Modifier
                .weight(1f)
                .verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                IntegratedField(
                    label = "Nombre",
                    value = form.name,
                    onValueChange = { v -> onChange { it.copy(name = v) } },
                    enabled = !form.saving,
                    modifier = Modifier.weight(1f),
                )
                IntegratedField(
                    label = "Apellidos",
                    value = form.lastname,
                    onValueChange = { v -> onChange { it.copy(lastname = v) } },
                    enabled = !form.saving,
                    modifier = Modifier.weight(1f),
                )
            }
            IntegratedField(
                label = "Usuario",
                value = form.username,
                onValueChange = { v -> onChange { it.copy(username = v) } },
                enabled = !form.saving,
            )
            IntegratedField(
                label = "Correo",
                value = form.email,
                onValueChange = { v -> onChange { it.copy(email = v) } },
                enabled = !form.saving,
            )
            HorizontalDivider(color = colors.border.copy(alpha = 0.45f))
            Text(
                text = "Deja en blanco si no deseas cambiar tu contraseña.",
                style = MaterialTheme.typography.bodySmall,
                color = colors.mutedForeground,
            )
            IntegratedField(
                label = "Contraseña actual (opcional)",
                value = form.currentPassword,
                onValueChange = { v -> onChange { it.copy(currentPassword = v) } },
                isPassword = true,
                enabled = !form.saving,
            )
            IntegratedField(
                label = "Nueva contraseña (mín. 8)",
                value = form.newPassword,
                onValueChange = { v -> onChange { it.copy(newPassword = v) } },
                isPassword = true,
                enabled = !form.saving,
            )
        }

        BodoquePrimaryButton(
            text = "Guardar cambios",
            onClick = onSave,
            loading = form.saving,
            modifier = Modifier.fillMaxWidth(),
        )
    }
}

@Composable
private fun SettingsUsersView(
    currentUser: AuthUser,
    users: List<ManagedUser>,
    loaded: Boolean,
    loading: Boolean,
    error: String?,
    onRefresh: () -> Unit,
    onCreate: () -> Unit,
    onEdit: (ManagedUser) -> Unit,
    onBack: () -> Unit,
    onClose: () -> Unit,
) {
    val colors = BodoqueTheme.colors
    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(18.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        IslandHeader(
            title = "Usuarios",
            subtitle = "${users.size} cuentas registradas",
            onBack = onBack,
            onClose = onClose,
            actions = {
                Box(
                    modifier = Modifier
                        .size(32.dp)
                        .clip(CircleShape)
                        .background(colors.muted.copy(alpha = 0.6f))
                        .clickable(enabled = !loading, onClick = onRefresh),
                    contentAlignment = Alignment.Center,
                ) {
                    if (loading) {
                        CircularProgressIndicator(
                            modifier = Modifier.size(14.dp),
                            strokeWidth = 2.dp,
                            color = colors.accent,
                        )
                    } else {
                        Icon(
                            painter = painterResource(R.drawable.ic_rotate_ccw),
                            contentDescription = "Actualizar usuarios",
                            tint = colors.titleForeground,
                            modifier = Modifier.size(14.dp),
                        )
                    }
                }
                Box(
                    modifier = Modifier
                        .height(32.dp)
                        .clip(RoundedCornerShape(999.dp))
                        .background(colors.primary)
                        .clickable(onClick = onCreate)
                        .padding(horizontal = 10.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(4.dp),
                    ) {
                        Icon(
                            painter = painterResource(R.drawable.ic_plus),
                            contentDescription = null,
                            tint = colors.primaryForeground,
                            modifier = Modifier.size(13.dp),
                        )
                        Text(
                            text = "Nuevo",
                            style = MaterialTheme.typography.labelSmall,
                            fontWeight = FontWeight.SemiBold,
                            color = colors.primaryForeground,
                        )
                    }
                }
            },
        )

        Column(
            modifier = Modifier
                .weight(1f)
                .verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            if (loading && !loaded) {
                repeat(4) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(16.dp))
                            .border(1.dp, colors.border.copy(alpha = 0.45f), RoundedCornerShape(16.dp))
                            .padding(12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        BodoqueSkeletonBar(modifier = Modifier.size(34.dp), height = 34.dp, cornerRadius = 11.dp)
                        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(5.dp)) {
                            BodoqueSkeletonBar(modifier = Modifier.fillMaxWidth(0.55f), height = 13.dp)
                            BodoqueSkeletonBar(modifier = Modifier.fillMaxWidth(0.8f), height = 10.dp)
                        }
                    }
                }
            } else if (error != null && users.isEmpty()) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(vertical = 28.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(text = error, style = MaterialTheme.typography.bodySmall, color = colors.danger)
                }
            } else {
                users.forEach { user ->
                    val isSelf = user.id == currentUser.id
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .alpha(if (user.isActive) 1f else 0.62f)
                            .clip(RoundedCornerShape(16.dp))
                            .background(colors.muted.copy(alpha = 0.35f))
                            .border(1.dp, colors.border.copy(alpha = 0.45f), RoundedCornerShape(16.dp))
                            .clickable { onEdit(user) }
                            .padding(11.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Box(
                            modifier = Modifier
                                .size(34.dp)
                                .clip(RoundedCornerShape(11.dp))
                                .background(colors.primary.copy(alpha = 0.18f)),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(
                                text = user.initials(),
                                style = MaterialTheme.typography.labelSmall,
                                fontWeight = FontWeight.Bold,
                                color = colors.accent,
                            )
                        }
                        Column(modifier = Modifier.weight(1f)) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(6.dp),
                            ) {
                                Text(
                                    text = user.displayName(),
                                    style = MaterialTheme.typography.bodyMedium,
                                    fontWeight = FontWeight.Medium,
                                    color = colors.titleForeground,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                    modifier = Modifier.weight(1f, fill = false),
                                )
                                if (isSelf) {
                                    BodoqueBadge(
                                        text = "Tú",
                                        textColor = colors.success,
                                        backgroundColor = colors.success.copy(alpha = 0.14f),
                                    )
                                }
                            }
                            Text(
                                text = "@${user.username} · ${user.email}",
                                style = MaterialTheme.typography.bodySmall,
                                color = colors.mutedForeground,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(5.dp),
                        ) {
                            BodoqueBadge(
                                text = if (user.role == "admin") "Admin" else "Staff",
                                textColor = if (user.role == "admin") colors.accent else colors.mutedForeground,
                                backgroundColor = (if (user.role == "admin") colors.accent else colors.mutedForeground).copy(alpha = 0.14f),
                            )
                            if (!user.isActive) {
                                BodoqueBadge(
                                    text = "Inactivo",
                                    textColor = colors.danger,
                                    backgroundColor = colors.danger.copy(alpha = 0.14f),
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun SettingsUserFormView(
    currentUser: AuthUser,
    form: AdminUserFormState,
    onChange: ((AdminUserFormState) -> AdminUserFormState) -> Unit,
    onSave: () -> Unit,
    onBack: () -> Unit,
    onClose: () -> Unit,
) {
    val colors = BodoqueTheme.colors
    val isEdit = form.editingId != null
    val isSelf = form.editingId == currentUser.id

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(18.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        IslandHeader(
            title = if (isEdit) "Editar usuario" else "Nuevo usuario",
            subtitle = if (isSelf) "No puedes desactivarte ni quitarte admin" else "Acceso y rol dentro de Bodoque",
            onBack = onBack,
            onClose = onClose,
        )

        Column(
            modifier = Modifier
                .weight(1f)
                .verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                IntegratedField(
                    label = "Nombre",
                    value = form.name,
                    onValueChange = { v -> onChange { it.copy(name = v) } },
                    enabled = !form.saving,
                    modifier = Modifier.weight(1f),
                )
                IntegratedField(
                    label = "Apellidos",
                    value = form.lastname,
                    onValueChange = { v -> onChange { it.copy(lastname = v) } },
                    enabled = !form.saving,
                    modifier = Modifier.weight(1f),
                )
            }
            IntegratedField(
                label = "Usuario",
                value = form.username,
                onValueChange = { v -> onChange { it.copy(username = v) } },
                enabled = !form.saving,
            )
            IntegratedField(
                label = "Correo",
                value = form.email,
                onValueChange = { v -> onChange { it.copy(email = v) } },
                enabled = !form.saving,
            )
            IntegratedField(
                label = if (isEdit) "Nueva contraseña (opcional)" else "Contraseña (mín. 8)",
                value = form.password,
                onValueChange = { v -> onChange { it.copy(password = v) } },
                isPassword = true,
                enabled = !form.saving,
            )

            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Text("Rol", style = MaterialTheme.typography.bodySmall, color = colors.mutedForeground)
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    RoleChip(
                        label = "Staff",
                        selected = form.role == "staff",
                        enabled = !isSelf && !form.saving,
                        onClick = { onChange { it.copy(role = "staff") } },
                    )
                    RoleChip(
                        label = "Admin",
                        selected = form.role == "admin",
                        enabled = !form.saving,
                        onClick = { onChange { it.copy(role = "admin") } },
                    )
                }
            }

            if (isEdit) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text("Cuenta activa", style = MaterialTheme.typography.bodySmall, color = colors.mutedForeground)
                    Switch(
                        checked = form.isActive,
                        onCheckedChange = { checked -> onChange { it.copy(isActive = checked) } },
                        enabled = !isSelf && !form.saving,
                        colors = SwitchDefaults.colors(
                            checkedThumbColor = colors.primaryForeground,
                            checkedTrackColor = colors.success,
                            uncheckedThumbColor = colors.mutedForeground,
                            uncheckedTrackColor = colors.muted,
                        ),
                    )
                }
            }
        }

        BodoquePrimaryButton(
            text = if (isEdit) "Guardar usuario" else "Crear usuario",
            onClick = onSave,
            loading = form.saving,
            modifier = Modifier.fillMaxWidth(),
        )
    }
}

@Composable
private fun RoleChip(
    label: String,
    selected: Boolean,
    enabled: Boolean,
    onClick: () -> Unit,
) {
    val colors = BodoqueTheme.colors
    val fg = if (selected) colors.accent else colors.mutedForeground
    val bg = if (selected) colors.accent.copy(alpha = 0.20f) else colors.muted.copy(alpha = 0.5f)
    val rim = if (selected) colors.accent.copy(alpha = 0.55f) else colors.border.copy(alpha = 0.5f)

    Box(
        modifier = Modifier
            .clip(RoundedCornerShape(999.dp))
            .background(bg)
            .border(1.dp, rim, RoundedCornerShape(999.dp))
            .clickable(enabled = enabled, onClick = onClick)
            .padding(horizontal = 14.dp, vertical = 6.dp),
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.labelMedium,
            fontWeight = FontWeight.SemiBold,
            color = fg,
        )
    }
}
