package dev.moicr.bodoque.ui.screens.products

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import dev.moicr.bodoque.ui.components.BodoqueModalSheet
import dev.moicr.bodoque.ui.components.BodoquePrimaryButton
import dev.moicr.bodoque.ui.components.BodoqueSecondaryButton
import dev.moicr.bodoque.ui.components.IntegratedField

@Composable
fun ProductFormSheet(
    form: ProductFormState,
    onUpdate: ((ProductFormState) -> ProductFormState) -> Unit,
    onSubmit: () -> Unit,
    onDismiss: () -> Unit,
) {
    val isEditing = form.editingId != null

    BodoqueModalSheet(
        title = if (isEditing) "Editar producto" else "Nuevo producto",
        subtitle = "Se usará en el selector de compras de clientes",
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
                    text = if (isEditing) "Guardar" else "Crear producto",
                    onClick = onSubmit,
                    loading = form.saving,
                    modifier = Modifier.weight(1.3f),
                )
            }
        },
    ) {
        IntegratedField(
            label = "Código *",
            value = form.code,
            onValueChange = { v -> onUpdate { it.copy(code = v) } },
            placeholder = "Ej. XACI285000",
            enabled = !form.saving,
            keyboardOptions = KeyboardOptions(
                capitalization = KeyboardCapitalization.Characters,
                imeAction = ImeAction.Next,
            ),
        )
        IntegratedField(
            label = "Nombre *",
            value = form.name,
            onValueChange = { v -> onUpdate { it.copy(name = v) } },
            placeholder = "Ej. Bolso de Hombro #20",
            enabled = !form.saving,
            keyboardOptions = KeyboardOptions(
                capitalization = KeyboardCapitalization.Sentences,
                imeAction = ImeAction.Next,
            ),
        )
        IntegratedField(
            label = "Precio por defecto (₡) *",
            value = form.defaultPrice,
            onValueChange = { v -> onUpdate { it.copy(defaultPrice = v) } },
            placeholder = "Ej. 5700",
            enabled = !form.saving,
            keyboardOptions = KeyboardOptions(
                keyboardType = KeyboardType.Decimal,
                imeAction = ImeAction.Next,
            ),
        )
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            IntegratedField(
                label = "Color",
                value = form.color,
                onValueChange = { v -> onUpdate { it.copy(color = v) } },
                placeholder = "Negro",
                enabled = !form.saving,
                keyboardOptions = KeyboardOptions(
                    capitalization = KeyboardCapitalization.Words,
                    imeAction = ImeAction.Next,
                ),
                modifier = Modifier.weight(1f),
            )
            IntegratedField(
                label = "Talla",
                value = form.size,
                onValueChange = { v -> onUpdate { it.copy(size = v) } },
                placeholder = "M / Única",
                enabled = !form.saving,
                keyboardOptions = KeyboardOptions(
                    capitalization = KeyboardCapitalization.Characters,
                    imeAction = ImeAction.Next,
                ),
                modifier = Modifier.weight(1f),
            )
        }
        IntegratedField(
            label = "Diseño / Referencia",
            value = form.designRef,
            onValueChange = { v -> onUpdate { it.copy(designRef = v) } },
            placeholder = "Opcional",
            enabled = !form.saving,
            keyboardOptions = KeyboardOptions(
                capitalization = KeyboardCapitalization.Sentences,
                imeAction = ImeAction.Done,
            ),
        )
    }
}
