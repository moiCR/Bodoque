package dev.moicr.bodoque.ui.screens.customerdetail

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import dev.moicr.bodoque.R
import dev.moicr.bodoque.data.api.Product
import dev.moicr.bodoque.ui.components.BodoqueCard
import dev.moicr.bodoque.ui.components.BodoqueIconButton
import dev.moicr.bodoque.ui.components.BodoqueModalSheet
import dev.moicr.bodoque.ui.components.BodoquePrimaryButton
import dev.moicr.bodoque.ui.components.BodoqueSecondaryButton
import dev.moicr.bodoque.ui.components.FieldRadius
import dev.moicr.bodoque.ui.components.IntegratedField
import dev.moicr.bodoque.ui.components.formatColones
import dev.moicr.bodoque.ui.theme.BodoqueTheme

@Composable
fun PurchaseFormSheet(
    form: PurchaseFormState,
    activeProducts: List<Product>,
    productsLoading: Boolean,
    onSelectProduct: (Product) -> Unit,
    onUpdate: ((PurchaseFormState) -> PurchaseFormState) -> Unit,
    onSubmit: () -> Unit,
    onDismiss: () -> Unit,
) {
    val colors = BodoqueTheme.colors
    var dropdownOpen by remember { mutableStateOf(false) }
    val hasCatalog = activeProducts.isNotEmpty()

    BodoqueModalSheet(
        title = "Agregar compra",
        subtitle = "Selecciona un producto del catálogo en base de datos",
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
                    text = "Agregar compra",
                    onClick = onSubmit,
                    enabled = hasCatalog && form.selectedProduct != null && !productsLoading,
                    loading = form.saving,
                    modifier = Modifier.weight(1.3f),
                )
            }
        },
    ) {
        if (productsLoading && !hasCatalog) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(vertical = 12.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                CircularProgressIndicator(
                    modifier = Modifier.size(18.dp),
                    strokeWidth = 2.dp,
                    color = colors.accent,
                )
                Text(
                    text = "Cargando catálogo de productos...",
                    style = MaterialTheme.typography.bodyMedium,
                    color = colors.mutedForeground,
                )
            }
        } else if (!hasCatalog) {
            BodoqueCard(cornerRadius = 16.dp, contentPadding = 16.dp) {
                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text(
                        text = "Catálogo vacío",
                        style = MaterialTheme.typography.titleSmall,
                        color = colors.warning,
                    )
                    Text(
                        text = "Debes registrar al menos un producto activo en la pestaña Productos antes de poder crear compras.",
                        style = MaterialTheme.typography.bodySmall,
                        color = colors.mutedForeground,
                    )
                }
            }
        } else {
            Box(modifier = Modifier.fillMaxWidth()) {
                val selectorShape = RoundedCornerShape(FieldRadius)
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .heightIn(min = 62.dp)
                        .clip(selectorShape)
                        .background(colors.inputBackground.copy(alpha = if (colors.isDark) 0.55f else 0.9f))
                        .border(
                            1.dp,
                            if (dropdownOpen) colors.ring else colors.border.copy(alpha = 0.8f),
                            selectorShape,
                        )
                        .clickable(enabled = !form.saving) { dropdownOpen = true }
                        .padding(horizontal = 16.dp, vertical = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = "Producto *",
                            style = MaterialTheme.typography.labelMedium,
                            color = if (dropdownOpen) colors.accent else colors.mutedForeground,
                        )
                        val selected = form.selectedProduct
                        Text(
                            text = selected?.let {
                                val variant = it.variantSummary()
                                if (variant.isNotEmpty()) "${it.name} · $variant" else it.name
                            } ?: "Seleccionar producto",
                            style = MaterialTheme.typography.bodyLarge,
                            color = colors.titleForeground,
                        )
                        if (selected != null) {
                            Text(
                                text = "${selected.code} · Base ${formatColones(selected.defaultPrice)}",
                                style = MaterialTheme.typography.bodySmall,
                                color = colors.mutedForeground,
                            )
                        }
                    }
                    Icon(
                        painter = painterResource(R.drawable.ic_chevron_down),
                        contentDescription = null,
                        tint = colors.mutedForeground,
                        modifier = Modifier.size(18.dp),
                    )
                }

                DropdownMenu(
                    expanded = dropdownOpen,
                    onDismissRequest = { dropdownOpen = false },
                    containerColor = colors.surface,
                    shape = RoundedCornerShape(16.dp),
                    modifier = Modifier
                        .fillMaxWidth(0.88f)
                        .border(1.dp, colors.border, RoundedCornerShape(16.dp)),
                ) {
                    activeProducts.forEach { product ->
                        val variant = product.variantSummary()
                        DropdownMenuItem(
                            text = {
                                Column {
                                    Text(
                                        text = product.name,
                                        style = MaterialTheme.typography.bodyMedium,
                                        color = colors.titleForeground,
                                    )
                                    Text(
                                        text = listOfNotNull(
                                            product.code,
                                            variant.takeIf { it.isNotEmpty() },
                                            formatColones(product.defaultPrice),
                                        ).joinToString(" · "),
                                        style = MaterialTheme.typography.bodySmall,
                                        color = colors.mutedForeground,
                                    )
                                }
                            },
                            onClick = {
                                dropdownOpen = false
                                onSelectProduct(product)
                            },
                        )
                    }
                }
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                BodoqueCard(
                    cornerRadius = FieldRadius,
                    contentPadding = 10.dp,
                    modifier = Modifier.weight(1f),
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        BodoqueIconButton(
                            iconRes = R.drawable.ic_minus,
                            contentDescription = "Disminuir cantidad",
                            onClick = {
                                onUpdate { it.copy(quantity = (it.quantity - 1).coerceAtLeast(1)) }
                            },
                            enabled = !form.saving && form.quantity > 1,
                            size = 34.dp,
                            iconSize = 14.dp,
                        )
                        Column(horizontalAlignment = Alignment.CenterHorizontally) {
                            Text(
                                text = "Cantidad",
                                style = MaterialTheme.typography.labelSmall,
                                color = colors.mutedForeground,
                            )
                            Text(
                                text = form.quantity.toString(),
                                style = MaterialTheme.typography.titleMedium,
                                color = colors.titleForeground,
                            )
                        }
                        BodoqueIconButton(
                            iconRes = R.drawable.ic_plus,
                            contentDescription = "Aumentar cantidad",
                            onClick = { onUpdate { it.copy(quantity = it.quantity + 1) } },
                            enabled = !form.saving,
                            size = 34.dp,
                            iconSize = 14.dp,
                        )
                    }
                }

                IntegratedField(
                    label = "Precio unitario (₡) *",
                    value = form.unitPrice,
                    onValueChange = { v -> onUpdate { it.copy(unitPrice = v) } },
                    enabled = !form.saving,
                    keyboardOptions = KeyboardOptions(
                        keyboardType = KeyboardType.Decimal,
                        imeAction = ImeAction.Next,
                    ),
                    modifier = Modifier.weight(1.1f),
                )
            }

            IntegratedField(
                label = "Fecha de compra (YYYY-MM-DD)",
                value = form.purchasedAt,
                onValueChange = { v -> onUpdate { it.copy(purchasedAt = v) } },
                enabled = !form.saving,
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Next),
            )

            IntegratedField(
                label = "Nota o talla especial",
                value = form.note,
                onValueChange = { v -> onUpdate { it.copy(note = v) } },
                placeholder = "Opcional",
                enabled = !form.saving,
                keyboardOptions = KeyboardOptions(
                    capitalization = KeyboardCapitalization.Sentences,
                    imeAction = ImeAction.Done,
                ),
            )
        }
    }
}
