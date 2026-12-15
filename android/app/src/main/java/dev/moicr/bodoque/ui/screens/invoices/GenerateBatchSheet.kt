package dev.moicr.bodoque.ui.screens.invoices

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
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import dev.moicr.bodoque.R
import dev.moicr.bodoque.ui.components.BodoqueCard
import dev.moicr.bodoque.ui.components.BodoqueModalSheet
import dev.moicr.bodoque.ui.components.BodoquePrimaryButton
import dev.moicr.bodoque.ui.components.BodoqueSecondaryButton
import dev.moicr.bodoque.ui.components.IntegratedField
import dev.moicr.bodoque.ui.components.formatColones
import dev.moicr.bodoque.ui.theme.BodoqueTheme
import java.util.Locale

@Composable
fun GenerateBatchSheet(
    form: GenerateBatchFormState,
    onUpdate: ((GenerateBatchFormState) -> GenerateBatchFormState) -> Unit,
    onReloadPreview: () -> Unit,
    onToggleCandidate: (String) -> Unit,
    onSelectAll: (Boolean) -> Unit,
    onSubmit: () -> Unit,
    onDismiss: () -> Unit,
) {
    val colors = BodoqueTheme.colors
    val selectedCandidates = form.candidates.filter { it.customerId in form.selectedCustomerIds }
    val selectedTotal = selectedCandidates.sumOf { it.total.toDoubleOrNull() ?: 0.0 }
    val allSelected = form.candidates.isNotEmpty() && form.selectedCustomerIds.size == form.candidates.size

    BodoqueModalSheet(
        title = "Generar corte global 2×2",
        subtitle = "Agrupa compras pendientes de clientes en hojas de 4 facturas",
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
                    text = if (selectedCandidates.isNotEmpty()) {
                        "Generar (${selectedCandidates.size})"
                    } else {
                        "Generar corte"
                    },
                    onClick = onSubmit,
                    enabled = !form.loadingPreview && selectedCandidates.isNotEmpty(),
                    loading = form.saving,
                    modifier = Modifier.weight(1.4f),
                )
            }
        },
    ) {
        IntegratedField(
            label = "Nombre del corte",
            value = form.name,
            onValueChange = { v -> onUpdate { it.copy(name = v) } },
            placeholder = "Corte sugerido",
            enabled = !form.saving,
        )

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

        IntegratedField(
            label = "Notas",
            value = form.notes,
            onValueChange = { v -> onUpdate { it.copy(notes = v) } },
            placeholder = "Notas opcionales",
            singleLine = false,
            enabled = !form.saving,
        )

        if (form.loadingPreview) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                CircularProgressIndicator(
                    modifier = Modifier.size(18.dp),
                    strokeWidth = 2.dp,
                    color = colors.accent,
                )
                Text(
                    text = "Calculando clientes pendientes...",
                    style = MaterialTheme.typography.bodySmall,
                    color = colors.mutedForeground,
                )
            }
        } else if (form.previewError != null) {
            BodoqueCard(cornerRadius = 16.dp, contentPadding = 14.dp) {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(
                        text = form.previewError,
                        style = MaterialTheme.typography.bodySmall,
                        color = colors.danger,
                    )
                    BodoqueSecondaryButton(
                        text = "Reintentar vista previa",
                        onClick = onReloadPreview,
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            }
        } else if (form.candidates.isEmpty()) {
            BodoqueCard(cornerRadius = 16.dp, contentPadding = 14.dp) {
                Text(
                    text = "No hay clientes con compras pendientes por facturar.",
                    style = MaterialTheme.typography.bodySmall,
                    color = colors.mutedForeground,
                )
            }
        } else {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = "${selectedCandidates.size}/${form.candidates.size} clientes · ${
                        formatColones(String.format(Locale.US, "%.2f", selectedTotal))
                    }",
                    style = MaterialTheme.typography.labelMedium,
                    color = colors.titleForeground,
                )
                Text(
                    text = if (allSelected) "Deseleccionar todos" else "Seleccionar todos",
                    style = MaterialTheme.typography.labelMedium,
                    color = colors.accent,
                    modifier = Modifier.clickable(enabled = !form.saving) {
                        onSelectAll(!allSelected)
                    },
                )
            }

            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                form.candidates.forEach { candidate ->
                    val selected = candidate.customerId in form.selectedCustomerIds
                    val rowShape = RoundedCornerShape(16.dp)
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(rowShape)
                            .background(
                                if (selected) colors.primary.copy(alpha = 0.16f) else colors.muted.copy(alpha = 0.7f),
                            )
                            .border(
                                1.dp,
                                if (selected) colors.primaryBorder.copy(alpha = 0.6f) else colors.border,
                                rowShape,
                            )
                            .clickable(enabled = !form.saving) {
                                onToggleCandidate(candidate.customerId)
                            }
                            .padding(horizontal = 14.dp, vertical = 12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        Box(
                            modifier = Modifier
                                .size(22.dp)
                                .clip(RoundedCornerShape(7.dp))
                                .background(if (selected) colors.primary else colors.surface)
                                .border(
                                    1.dp,
                                    if (selected) colors.primaryBorder else colors.border,
                                    RoundedCornerShape(7.dp),
                                ),
                            contentAlignment = Alignment.Center,
                        ) {
                            if (selected) {
                                Icon(
                                    painter = painterResource(R.drawable.ic_check),
                                    contentDescription = null,
                                    tint = colors.primaryForeground,
                                    modifier = Modifier.size(13.dp),
                                )
                            }
                        }

                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = candidate.customerName,
                                style = MaterialTheme.typography.titleSmall,
                                color = colors.titleForeground,
                            )
                            Text(
                                text = "${candidate.itemsCount} productos · desde ${candidate.periodStart}",
                                style = MaterialTheme.typography.bodySmall,
                                color = colors.mutedForeground,
                            )
                        }

                        Text(
                            text = formatColones(candidate.remainingAmount),
                            style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.SemiBold),
                            color = colors.warning,
                        )
                    }
                }
            }
        }
    }
}
