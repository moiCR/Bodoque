package dev.moicr.bodoque.ui.screens.customerdetail

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import dev.moicr.bodoque.ui.components.BodoqueModalSheet
import dev.moicr.bodoque.ui.components.BodoquePrimaryButton
import dev.moicr.bodoque.ui.components.BodoqueSecondaryButton
import dev.moicr.bodoque.ui.components.IntegratedField
import dev.moicr.bodoque.ui.components.formatColones
import dev.moicr.bodoque.ui.theme.BodoqueTheme

private val PaymentMethods = listOf("SINPE", "Efectivo", "Transferencia")

@Composable
fun PaymentSheet(
    form: PaymentFormState,
    onUpdate: ((PaymentFormState) -> PaymentFormState) -> Unit,
    onSubmit: () -> Unit,
    onDismiss: () -> Unit,
) {
    val colors = BodoqueTheme.colors
    val subtitle = when (val target = form.target) {
        is PaymentTarget.Purchase ->
            "${target.item.description} · Pendiente ${formatColones(target.item.remainingAmount)}"
        is PaymentTarget.Invoice ->
            "Factura #${target.invoice.invoiceNumber} · Pendiente ${formatColones(target.invoice.remainingAmount)}"
    }

    BodoqueModalSheet(
        title = "Registrar abono",
        subtitle = subtitle,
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
                    text = "Registrar abono",
                    onClick = onSubmit,
                    loading = form.saving,
                    modifier = Modifier.weight(1.3f),
                )
            }
        },
    ) {
        IntegratedField(
            label = "Monto del abono (₡) *",
            value = form.amount,
            onValueChange = { v -> onUpdate { it.copy(amount = v) } },
            enabled = !form.saving,
            keyboardOptions = KeyboardOptions(
                keyboardType = KeyboardType.Decimal,
                imeAction = ImeAction.Next,
            ),
        )

        Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Text(
                text = "Método de pago",
                style = MaterialTheme.typography.labelMedium,
                color = colors.mutedForeground,
            )
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                PaymentMethods.forEach { method ->
                    val selected = form.method == method
                    val shape = RoundedCornerShape(14.dp)
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .height(42.dp)
                            .clip(shape)
                            .background(if (selected) colors.primary else colors.secondary)
                            .border(
                                1.dp,
                                if (selected) colors.primaryBorder else colors.border,
                                shape,
                            )
                            .clickable(enabled = !form.saving) {
                                onUpdate { it.copy(method = method) }
                            },
                        contentAlignment = Alignment.Center,
                    ) {
                        Text(
                            text = method,
                            style = MaterialTheme.typography.labelMedium,
                            color = if (selected) colors.primaryForeground else colors.foreground,
                        )
                    }
                }
            }
        }

        IntegratedField(
            label = "Referencia / Comprobante",
            value = form.reference,
            onValueChange = { v -> onUpdate { it.copy(reference = v) } },
            placeholder = "Número de comprobante (opcional)",
            enabled = !form.saving,
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Next),
        )

        IntegratedField(
            label = "Notas",
            value = form.notes,
            onValueChange = { v -> onUpdate { it.copy(notes = v) } },
            placeholder = "Observación opcional",
            enabled = !form.saving,
            keyboardOptions = KeyboardOptions(
                capitalization = KeyboardCapitalization.Sentences,
                imeAction = ImeAction.Done,
            ),
        )
    }
}

@Composable
fun GenerateCustomerInvoiceSheet(
    form: GenerateCustomerInvoiceFormState,
    onUpdate: ((GenerateCustomerInvoiceFormState) -> GenerateCustomerInvoiceFormState) -> Unit,
    onSubmit: () -> Unit,
    onDismiss: () -> Unit,
) {
    BodoqueModalSheet(
        title = "Generar factura individual",
        subtitle = "Agrupa las compras sin facturar de este cliente",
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
                    text = "Generar factura",
                    onClick = onSubmit,
                    loading = form.saving,
                    modifier = Modifier.weight(1.3f),
                )
            }
        },
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            IntegratedField(
                label = "Emisión",
                value = form.issueDate,
                onValueChange = { v -> onUpdate { it.copy(issueDate = v) } },
                enabled = !form.saving,
                modifier = Modifier.weight(1f),
            )
            IntegratedField(
                label = "Vencimiento",
                value = form.dueDate,
                onValueChange = { v -> onUpdate { it.copy(dueDate = v) } },
                enabled = !form.saving,
                modifier = Modifier.weight(1f),
            )
        }
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            IntegratedField(
                label = "Envío (₡)",
                value = form.shippingCost,
                onValueChange = { v -> onUpdate { it.copy(shippingCost = v) } },
                enabled = !form.saving,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
                modifier = Modifier.weight(1f),
            )
            IntegratedField(
                label = "Descuento (₡)",
                value = form.discount,
                onValueChange = { v -> onUpdate { it.copy(discount = v) } },
                enabled = !form.saving,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
                modifier = Modifier.weight(1f),
            )
        }
        IntegratedField(
            label = "Notas",
            value = form.notes,
            onValueChange = { v -> onUpdate { it.copy(notes = v) } },
            placeholder = "Notas opcionales",
            singleLine = false,
            enabled = !form.saving,
        )
    }
}
