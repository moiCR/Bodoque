package dev.moicr.bodoque.ui.components

import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.dp
import dev.moicr.bodoque.R
import dev.moicr.bodoque.data.location.NavigationApp
import dev.moicr.bodoque.data.location.NavigationHelper
import dev.moicr.bodoque.ui.theme.BodoqueTheme

data class TravelDestination(
    val customerName: String,
    val address: String?,
    val latitude: Double,
    val longitude: Double,
)

@Composable
fun NavigationChooserSheet(
    destination: TravelDestination,
    onDismiss: () -> Unit,
    onError: (String) -> Unit,
) {
    val context = LocalContext.current
    val coords = NavigationHelper.formatCoordinates(destination.latitude, destination.longitude)
    val subtitle = destination.address?.trim()?.takeIf { it.isNotEmpty() }
        ?.let { "$it · $coords" } ?: coords

    BodoqueModalSheet(
        title = "Viajar a ${destination.customerName}",
        subtitle = subtitle,
        onDismiss = onDismiss,
    ) {
        NavigationAppOptionCard(
            title = "Waze",
            subtitle = "Navegación asistida en tiempo real",
            iconRes = R.drawable.ic_waze,
            onClick = {
                onDismiss()
                NavigationHelper.openNavigation(
                    context = context,
                    app = NavigationApp.Waze,
                    latitude = destination.latitude,
                    longitude = destination.longitude,
                ).onFailure { err ->
                    onError(err.message ?: "No se pudo abrir Waze")
                }
            },
        )

        NavigationAppOptionCard(
            title = "Google Maps",
            subtitle = "Abrir ruta e indicaciones",
            iconRes = R.drawable.ic_google_maps,
            onClick = {
                onDismiss()
                NavigationHelper.openNavigation(
                    context = context,
                    app = NavigationApp.GoogleMaps,
                    latitude = destination.latitude,
                    longitude = destination.longitude,
                ).onFailure { err ->
                    onError(err.message ?: "No se pudo abrir Google Maps")
                }
            },
        )
    }
}

@Composable
private fun NavigationAppOptionCard(
    title: String,
    subtitle: String,
    iconRes: Int,
    onClick: () -> Unit,
) {
    val colors = BodoqueTheme.colors
    BodoqueCard(
        cornerRadius = 18.dp,
        contentPadding = 16.dp,
        onClick = onClick,
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Image(
                painter = painterResource(iconRes),
                contentDescription = title,
                contentScale = ContentScale.Fit,
                modifier = Modifier
                    .size(42.dp)
                    .clip(RoundedCornerShape(10.dp)),
            )
            Column(
                modifier = Modifier.weight(1f),
                verticalArrangement = Arrangement.spacedBy(2.dp),
            ) {
                Text(
                    text = title,
                    style = MaterialTheme.typography.titleMedium,
                    color = colors.titleForeground,
                )
                Text(
                    text = subtitle,
                    style = MaterialTheme.typography.bodySmall,
                    color = colors.mutedForeground,
                )
            }
            Icon(
                painter = painterResource(R.drawable.ic_chevron_right),
                contentDescription = null,
                tint = colors.mutedForeground,
                modifier = Modifier.size(18.dp),
            )
        }
    }
}
