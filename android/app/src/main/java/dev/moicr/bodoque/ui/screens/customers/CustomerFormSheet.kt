package dev.moicr.bodoque.ui.screens.customers

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import dev.moicr.bodoque.R
import dev.moicr.bodoque.data.location.LocationHelper
import dev.moicr.bodoque.data.location.NavigationHelper
import dev.moicr.bodoque.ui.components.BodoqueIconButton
import dev.moicr.bodoque.ui.components.BodoqueModalSheet
import dev.moicr.bodoque.ui.components.BodoquePrimaryButton
import dev.moicr.bodoque.ui.components.BodoqueSecondaryButton
import dev.moicr.bodoque.ui.components.FieldRadius
import dev.moicr.bodoque.ui.components.IntegratedField
import dev.moicr.bodoque.ui.components.rememberLocationAction
import dev.moicr.bodoque.ui.theme.BodoqueTheme

@Composable
fun CustomerFormSheet(
    form: CustomerFormState,
    locationHelper: LocationHelper,
    onUpdate: ((CustomerFormState) -> CustomerFormState) -> Unit,
    onCaptureLocation: () -> Unit,
    onClearLocation: () -> Unit,
    onLocationPermissionDenied: () -> Unit,
    onSubmit: () -> Unit,
    onDismiss: () -> Unit,
) {
    val colors = BodoqueTheme.colors
    val isEditing = form.editingId != null
    val requestLocation = rememberLocationAction(
        locationHelper = locationHelper,
        onPermissionDenied = onLocationPermissionDenied,
        onGranted = onCaptureLocation,
    )
    val hasCoords = form.latitude != null && form.longitude != null

    BodoqueModalSheet(
        title = if (isEditing) "Editar cliente" else "Nuevo cliente",
        subtitle = "Completa los datos de contacto, ubicación y envío",
        onDismiss = onDismiss,
        footer = {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                BodoqueSecondaryButton(
                    text = "Cancelar",
                    onClick = onDismiss,
                    enabled = !form.saving,
                    modifier = Modifier.weight(1f),
                )
                BodoquePrimaryButton(
                    text = if (isEditing) "Guardar" else "Crear cliente",
                    onClick = onSubmit,
                    loading = form.saving,
                    modifier = Modifier.weight(1.3f),
                )
            }
        },
    ) {
        IntegratedField(
            label = "Nombre *",
            value = form.name,
            onValueChange = { v -> onUpdate { it.copy(name = v) } },
            placeholder = "Ej. María González",
            enabled = !form.saving,
            keyboardOptions = KeyboardOptions(
                capitalization = KeyboardCapitalization.Words,
                imeAction = ImeAction.Next,
            ),
        )
        IntegratedField(
            label = "Teléfono",
            value = form.phone,
            onValueChange = { v -> onUpdate { it.copy(phone = v) } },
            placeholder = "8888-8888",
            enabled = !form.saving,
            keyboardOptions = KeyboardOptions(
                keyboardType = KeyboardType.Phone,
                imeAction = ImeAction.Next,
            ),
        )
        IntegratedField(
            label = "Correo",
            value = form.email,
            onValueChange = { v -> onUpdate { it.copy(email = v) } },
            placeholder = "cliente@correo.com",
            enabled = !form.saving,
            keyboardOptions = KeyboardOptions(
                keyboardType = KeyboardType.Email,
                imeAction = ImeAction.Next,
            ),
        )
        IntegratedField(
            label = "Dirección",
            value = form.address,
            onValueChange = { v -> onUpdate { it.copy(address = v) } },
            placeholder = "Provincia, cantón, señas exactas",
            singleLine = false,
            enabled = !form.saving,
            keyboardOptions = KeyboardOptions(
                capitalization = KeyboardCapitalization.Sentences,
                imeAction = ImeAction.Next,
            ),
        )

        val gpsShape = RoundedCornerShape(FieldRadius)
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .clip(gpsShape)
                .background(colors.inputBackground.copy(alpha = if (colors.isDark) 0.45f else 0.85f))
                .border(1.dp, colors.border.copy(alpha = 0.78f), gpsShape)
                .clickable(enabled = !form.saving && !form.locating) { requestLocation() }
                .padding(horizontal = 14.dp, vertical = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Box(
                modifier = Modifier
                    .size(36.dp)
                    .clip(RoundedCornerShape(10.dp))
                    .background(
                        if (hasCoords) colors.success.copy(alpha = 0.14f) else colors.primary.copy(alpha = 0.18f),
                    ),
                contentAlignment = Alignment.Center,
            ) {
                if (form.locating) {
                    CircularProgressIndicator(
                        modifier = Modifier.size(16.dp),
                        strokeWidth = 2.dp,
                        color = colors.accent,
                    )
                } else {
                    Icon(
                        painter = painterResource(R.drawable.ic_locate_fixed),
                        contentDescription = null,
                        tint = if (hasCoords) colors.success else colors.accent,
                        modifier = Modifier.size(18.dp),
                    )
                }
            }
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = if (form.locating) {
                        "Obteniendo ubicación GPS..."
                    } else if (hasCoords) {
                        "Ubicación GPS capturada"
                    } else {
                        "Usar ubicación actual"
                    },
                    style = MaterialTheme.typography.titleSmall,
                    color = colors.titleForeground,
                )
                Text(
                    text = if (hasCoords) {
                        NavigationHelper.formatCoordinates(form.latitude!!, form.longitude!!)
                    } else {
                        "Toca para guardar latitud y longitud del GPS"
                    },
                    style = MaterialTheme.typography.bodySmall,
                    color = colors.mutedForeground,
                )
            }
            if (hasCoords && !form.locating) {
                BodoqueIconButton(
                    iconRes = R.drawable.ic_close,
                    contentDescription = "Quitar coordenadas",
                    onClick = onClearLocation,
                    enabled = !form.saving,
                    size = 30.dp,
                    iconSize = 13.dp,
                )
            }
        }

        IntegratedField(
            label = "Envío por defecto (₡)",
            value = form.defaultShipping,
            onValueChange = { v -> onUpdate { it.copy(defaultShipping = v) } },
            placeholder = "0",
            enabled = !form.saving,
            keyboardOptions = KeyboardOptions(
                keyboardType = KeyboardType.Decimal,
                imeAction = ImeAction.Next,
            ),
        )
        IntegratedField(
            label = "Notas",
            value = form.notes,
            onValueChange = { v -> onUpdate { it.copy(notes = v) } },
            placeholder = "Observaciones opcionales",
            singleLine = false,
            enabled = !form.saving,
            keyboardOptions = KeyboardOptions(
                capitalization = KeyboardCapitalization.Sentences,
                imeAction = ImeAction.Done,
            ),
        )
    }
}
