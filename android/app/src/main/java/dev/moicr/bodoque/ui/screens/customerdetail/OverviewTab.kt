package dev.moicr.bodoque.ui.screens.customerdetail

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import dev.moicr.bodoque.R
import dev.moicr.bodoque.data.location.NavigationHelper
import dev.moicr.bodoque.data.store.CachedCustomerDetail
import dev.moicr.bodoque.ui.components.ActionMenuEntry
import dev.moicr.bodoque.ui.components.BodoqueActionMenu
import dev.moicr.bodoque.ui.components.BodoqueBadge
import dev.moicr.bodoque.ui.components.BodoqueCard
import dev.moicr.bodoque.ui.components.BodoqueIconButton
import dev.moicr.bodoque.ui.components.BodoquePrimaryButton
import dev.moicr.bodoque.ui.components.BodoqueSecondaryButton
import dev.moicr.bodoque.ui.components.formatColones
import dev.moicr.bodoque.ui.components.isPositiveAmount
import dev.moicr.bodoque.ui.theme.BodoqueTheme

@Composable
fun OverviewTab(
    detail: CachedCustomerDetail,
    locationBusy: Boolean,
    activeToggleBusy: Boolean,
    onCallCustomer: (String) -> Unit,
    onCaptureLocation: () -> Unit,
    onClearLocation: () -> Unit,
    onTravel: () -> Unit,
    onToggleActive: () -> Unit,
    onGoPurchases: () -> Unit,
    onGoInvoices: () -> Unit,
) {
    val colors = BodoqueTheme.colors
    val customer = detail.customer
    val hasCoords = customer.latitude != null && customer.longitude != null
    val cleanPhone = customer.phone?.let { NavigationHelper.sanitizePhoneForTel(it) }.orEmpty()
    val hasPhone = cleanPhone.isNotEmpty()

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(
            start = 18.dp,
            end = 18.dp,
            top = 6.dp,
            bottom = 112.dp,
        ),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                SummaryKpiCard(
                    title = "Comprados",
                    value = customer.productsCount.toString(),
                    subtitle = "${detail.purchaseSummary.uninvoicedCount} sin facturar",
                    valueColor = colors.titleForeground,
                    onClick = onGoPurchases,
                    modifier = Modifier.weight(1f),
                )
                SummaryKpiCard(
                    title = "Total pagado",
                    value = formatColones(customer.totalPaid),
                    subtitle = "${detail.invoiceSummary.paidCount} fact. pagadas",
                    valueColor = colors.success,
                    onClick = onGoInvoices,
                    modifier = Modifier.weight(1f),
                )
            }
        }

        item {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                SummaryKpiCard(
                    title = "Saldo pendiente",
                    value = formatColones(customer.totalOwed),
                    subtitle = if (isPositiveAmount(customer.totalOwed)) "Por cobrar" else "Al día",
                    valueColor = if (isPositiveAmount(customer.totalOwed)) colors.warning else colors.mutedForeground,
                    onClick = onGoInvoices,
                    modifier = Modifier.weight(1f),
                )
                SummaryKpiCard(
                    title = "Sin facturar",
                    value = formatColones(detail.purchaseSummary.uninvoicedTotal),
                    subtitle = "${detail.purchaseSummary.uninvoicedCount} ítems",
                    valueColor = colors.accent,
                    onClick = onGoPurchases,
                    modifier = Modifier.weight(1f),
                )
            }
        }

        item {
            BodoqueCard {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(10.dp),
                            modifier = Modifier.weight(1f),
                        ) {
                            Box(
                                modifier = Modifier
                                    .size(36.dp)
                                    .clip(RoundedCornerShape(10.dp))
                                    .background(
                                        if (hasCoords) {
                                            colors.success.copy(alpha = 0.14f)
                                        } else {
                                            colors.primary.copy(alpha = 0.18f)
                                        },
                                    ),
                                contentAlignment = Alignment.Center,
                            ) {
                                if (locationBusy) {
                                    CircularProgressIndicator(
                                        modifier = Modifier.size(16.dp),
                                        strokeWidth = 2.dp,
                                        color = colors.accent,
                                    )
                                } else {
                                    Icon(
                                        painter = painterResource(
                                            if (hasCoords) R.drawable.ic_pin else R.drawable.ic_locate_fixed,
                                        ),
                                        contentDescription = null,
                                        tint = if (hasCoords) colors.success else colors.accent,
                                        modifier = Modifier.size(17.dp),
                                    )
                                }
                            }
                            Column {
                                Text(
                                    text = if (hasCoords) "Ubicación guardada" else "Sin ubicación GPS",
                                    style = MaterialTheme.typography.titleSmall,
                                    color = colors.titleForeground,
                                )
                                Text(
                                    text = if (hasCoords) {
                                        NavigationHelper.formatCoordinates(
                                            customer.latitude!!,
                                            customer.longitude!!,
                                        )
                                    } else {
                                        "Captura las coordenadas para viajar con Waze o Maps"
                                    },
                                    style = MaterialTheme.typography.bodySmall,
                                    color = colors.mutedForeground,
                                )
                            }
                        }

                        if (hasCoords) {
                            BodoqueActionMenu(
                                busy = locationBusy,
                                items = listOf(
                                    ActionMenuEntry(
                                        label = "Actualizar ubicación GPS",
                                        iconRes = R.drawable.ic_locate_fixed,
                                        onClick = onCaptureLocation,
                                    ),
                                    ActionMenuEntry(
                                        label = "Quitar ubicación",
                                        iconRes = R.drawable.ic_trash,
                                        isDestructive = true,
                                        onClick = onClearLocation,
                                    ),
                                ),
                            )
                        }
                    }

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        if (hasCoords) {
                            BodoquePrimaryButton(
                                text = "Viajar",
                                onClick = onTravel,
                                enabled = !locationBusy,
                                modifier = Modifier.weight(1f),
                            )
                        } else {
                            BodoquePrimaryButton(
                                text = if (locationBusy) "Obteniendo..." else "Ubicación actual",
                                onClick = onCaptureLocation,
                                loading = locationBusy,
                                modifier = Modifier.weight(1f),
                            )
                        }

                        if (hasPhone) {
                            BodoqueIconButton(
                                iconRes = R.drawable.ic_phone,
                                contentDescription = "Llamar a ${customer.name}",
                                onClick = { onCallCustomer(customer.phone!!) },
                                size = 48.dp,
                                iconSize = 19.dp,
                            )
                        }
                    }
                }
            }
        }

        item {
            BodoqueCard {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Text(
                            text = "Información del cliente",
                            style = MaterialTheme.typography.titleMedium,
                            color = colors.titleForeground,
                        )
                        BodoqueBadge(
                            text = if (customer.isActive) "Activo" else "Inactivo",
                            textColor = if (customer.isActive) colors.success else colors.mutedForeground,
                            backgroundColor = if (customer.isActive) {
                                colors.success.copy(alpha = 0.14f)
                            } else {
                                colors.mutedForeground.copy(alpha = 0.14f)
                            },
                        )
                    }

                    HorizontalDivider(color = colors.border.copy(alpha = 0.55f))

                    DetailInfoRow("Teléfono", customer.phone?.ifBlank { null } ?: "Sin teléfono")
                    DetailInfoRow("Correo", customer.email?.ifBlank { null } ?: "Sin correo")
                    DetailInfoRow("Dirección", customer.address?.ifBlank { null } ?: "Sin dirección")
                    DetailInfoRow("Envío base", formatColones(customer.defaultShipping))
                    if (!customer.notes.isNullOrBlank()) {
                        DetailInfoRow("Notas", customer.notes)
                    }
                }
            }
        }

        item {
            BodoqueSecondaryButton(
                text = if (activeToggleBusy) {
                    "Actualizando..."
                } else if (customer.isActive) {
                    "Desactivar cliente"
                } else {
                    "Reactivar cliente"
                },
                onClick = onToggleActive,
                enabled = !activeToggleBusy,
                danger = customer.isActive,
                modifier = Modifier.fillMaxWidth(),
            )
        }
    }
}

@Composable
private fun SummaryKpiCard(
    title: String,
    value: String,
    subtitle: String,
    valueColor: Color,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = BodoqueTheme.colors
    BodoqueCard(
        onClick = onClick,
        contentPadding = 16.dp,
        modifier = modifier,
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(
                text = title,
                style = MaterialTheme.typography.labelSmall,
                color = colors.mutedForeground,
            )
            Text(
                text = value,
                style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.Bold),
                color = valueColor,
                maxLines = 1,
            )
            Text(
                text = subtitle,
                style = MaterialTheme.typography.bodySmall,
                color = colors.mutedForeground,
                maxLines = 1,
            )
        }
    }
}

@Composable
private fun DetailInfoRow(label: String, value: String) {
    val colors = BodoqueTheme.colors
    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
        Text(
            text = label,
            style = MaterialTheme.typography.labelSmall,
            color = colors.mutedForeground,
        )
        Text(
            text = value,
            style = MaterialTheme.typography.bodyMedium,
            color = colors.titleForeground,
        )
    }
}
