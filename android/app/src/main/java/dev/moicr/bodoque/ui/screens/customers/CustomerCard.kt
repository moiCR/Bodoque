package dev.moicr.bodoque.ui.screens.customers

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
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
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.moicr.bodoque.R
import dev.moicr.bodoque.data.api.Customer
import dev.moicr.bodoque.data.location.NavigationHelper
import dev.moicr.bodoque.ui.components.BodoqueBadge
import dev.moicr.bodoque.ui.components.BodoqueCard
import dev.moicr.bodoque.ui.components.BodoqueIconButton
import dev.moicr.bodoque.ui.components.customerInitials
import dev.moicr.bodoque.ui.components.formatColones
import dev.moicr.bodoque.ui.components.isPositiveAmount
import dev.moicr.bodoque.ui.theme.BodoqueTheme

@Composable
fun CustomerCard(
    customer: Customer,
    onClick: () -> Unit,
    onCall: (() -> Unit)? = null,
    onTravel: (() -> Unit)? = null,
    modifier: Modifier = Modifier,
) {
    val colors = BodoqueTheme.colors
    val hasDebt = isPositiveAmount(customer.totalOwed)
    val hasPhone = !customer.phone.isNullOrBlank() &&
        NavigationHelper.sanitizePhoneForTel(customer.phone).isNotEmpty()
    val hasLocation = customer.latitude != null && customer.longitude != null
    val addressOrPhone = listOfNotNull(
        customer.address?.trim()?.takeIf { it.isNotEmpty() },
        customer.phone?.trim()?.takeIf { it.isNotEmpty() },
    ).joinToString(" · ").ifEmpty { "Sin dirección registrada" }

    BodoqueCard(onClick = onClick, modifier = modifier) {
        Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Box(
                    modifier = Modifier
                        .size(44.dp)
                        .clip(RoundedCornerShape(14.dp))
                        .background(colors.primary.copy(alpha = if (colors.isDark) 0.30f else 0.12f))
                        .border(
                            1.dp,
                            colors.primaryBorder.copy(alpha = 0.28f),
                            RoundedCornerShape(14.dp),
                        ),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = customerInitials(customer.name),
                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                        color = if (colors.isDark) colors.accent else colors.primary,
                    )
                }

                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(2.dp),
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Text(
                            text = customer.name,
                            style = MaterialTheme.typography.titleMedium,
                            color = colors.titleForeground,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f, fill = false),
                        )
                        if (!customer.isActive) {
                            BodoqueBadge(
                                text = "Inactivo",
                                textColor = colors.mutedForeground,
                                backgroundColor = colors.mutedForeground.copy(alpha = 0.14f),
                            )
                        }
                    }
                    Text(
                        text = addressOrPhone,
                        style = MaterialTheme.typography.bodySmall,
                        color = colors.mutedForeground,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }

                if (hasPhone && onCall != null) {
                    BodoqueIconButton(
                        iconRes = R.drawable.ic_phone,
                        contentDescription = "Llamar a ${customer.name}",
                        onClick = onCall,
                        size = 34.dp,
                        iconSize = 15.dp,
                    )
                }
                if (hasLocation && onTravel != null) {
                    BodoqueIconButton(
                        iconRes = R.drawable.ic_navigation,
                        contentDescription = "Viajar a ${customer.name}",
                        onClick = onTravel,
                        primary = true,
                        size = 34.dp,
                        iconSize = 15.dp,
                    )
                }

                Icon(
                    painter = painterResource(R.drawable.ic_chevron_right),
                    contentDescription = null,
                    tint = colors.mutedForeground,
                    modifier = Modifier.size(17.dp),
                )
            }

            HorizontalDivider(color = colors.border.copy(alpha = 0.55f))

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                MetricCell(
                    label = "Productos",
                    value = customer.productsCount.toString(),
                    valueColor = colors.titleForeground,
                    modifier = Modifier.weight(1f),
                )
                MetricCell(
                    label = "Pagado",
                    value = formatColones(customer.totalPaid),
                    valueColor = colors.success,
                    modifier = Modifier.weight(1f),
                )
                MetricCell(
                    label = "Debe",
                    value = formatColones(customer.totalOwed),
                    valueColor = if (hasDebt) colors.warning else colors.mutedForeground,
                    modifier = Modifier.weight(1f),
                )
            }
        }
    }
}

@Composable
private fun MetricCell(
    label: String,
    value: String,
    valueColor: Color,
    modifier: Modifier = Modifier,
) {
    val colors = BodoqueTheme.colors
    Column(
        modifier = modifier.padding(end = 4.dp),
        verticalArrangement = Arrangement.spacedBy(2.dp),
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.labelSmall,
            color = colors.mutedForeground,
        )
        Text(
            text = value,
            style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.SemiBold),
            color = valueColor,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}
