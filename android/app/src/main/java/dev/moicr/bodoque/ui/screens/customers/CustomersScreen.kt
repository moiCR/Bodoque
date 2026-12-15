package dev.moicr.bodoque.ui.screens.customers

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.moicr.bodoque.R
import dev.moicr.bodoque.ui.components.BodoqueCard
import dev.moicr.bodoque.ui.components.BodoqueCardSkeletonList
import dev.moicr.bodoque.ui.components.BodoqueIconButton
import dev.moicr.bodoque.ui.components.BodoquePrimaryButton
import dev.moicr.bodoque.ui.components.IntegratedSearchBar
import dev.moicr.bodoque.ui.components.NavigationChooserSheet
import dev.moicr.bodoque.ui.components.rememberPhoneCallAction
import dev.moicr.bodoque.ui.theme.BodoqueTheme

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun CustomersScreen(
    viewModel: CustomersViewModel,
    onOpenCustomer: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = BodoqueTheme.colors
    val listState by viewModel.listState.collectAsStateWithLifecycle()
    val filtered = viewModel.filteredCustomers()
    val hasQuery = viewModel.searchQuery.isNotBlank()
    val placeCall = rememberPhoneCallAction(onCallError = viewModel::notifyError)

    PullToRefreshBox(
        isRefreshing = viewModel.refreshing,
        onRefresh = viewModel::refresh,
        modifier = modifier
            .fillMaxSize()
            .background(colors.background)
            .statusBarsPadding(),
    ) {
        LazyColumn(
            modifier = Modifier.fillMaxSize(),
            contentPadding = PaddingValues(
                start = 18.dp,
                end = 18.dp,
                top = 18.dp,
                bottom = 112.dp,
            ),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            item {
                Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Column {
                            Text(
                                text = "Clientes",
                                style = MaterialTheme.typography.headlineMedium,
                                color = colors.titleForeground,
                            )
                            val countText = if (filtered.size == 1) "1 cliente" else "${filtered.size} clientes"
                            Text(
                                text = countText,
                                style = MaterialTheme.typography.bodySmall,
                                color = colors.mutedForeground,
                            )
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            BodoqueIconButton(
                                iconRes = R.drawable.ic_rotate_ccw,
                                contentDescription = "Actualizar clientes",
                                onClick = viewModel::refresh,
                                enabled = !viewModel.loading && !viewModel.refreshing,
                            )
                            BodoqueIconButton(
                                iconRes = R.drawable.ic_plus,
                                contentDescription = "Nuevo cliente",
                                onClick = viewModel::openCreateForm,
                                primary = true,
                            )
                        }
                    }

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        IntegratedSearchBar(
                            query = viewModel.searchQuery,
                            onQueryChange = viewModel::onQueryChange,
                            placeholder = "Buscar por nombre, teléfono o dirección...",
                            modifier = Modifier.weight(1f),
                        )

                        val activeChipShape = RoundedCornerShape(24.dp)
                        val chipBg = if (viewModel.includeInactive) {
                            colors.primary
                        } else {
                            colors.secondary.copy(alpha = if (colors.isDark) 0.72f else 1f)
                        }
                        val chipBorder = if (viewModel.includeInactive) {
                            colors.primaryBorder
                        } else {
                            colors.border
                        }
                        val chipFg = if (viewModel.includeInactive) {
                            colors.primaryForeground
                        } else {
                            colors.mutedForeground
                        }

                        Box(
                            modifier = Modifier
                                .height(44.dp)
                                .clip(activeChipShape)
                                .background(chipBg)
                                .border(1.dp, chipBorder, activeChipShape)
                                .clickable(onClick = viewModel::toggleIncludeInactive)
                                .padding(horizontal = 14.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(
                                text = "Inactivos",
                                style = MaterialTheme.typography.labelMedium,
                                color = chipFg,
                            )
                        }
                    }
                }
            }

            if (viewModel.loading && listState.customers.isEmpty()) {
                item {
                    BodoqueCardSkeletonList(count = 3)
                }
            } else if (viewModel.error != null && listState.customers.isEmpty()) {
                item {
                    BodoqueCard {
                        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                            Text(
                                text = "No se pudieron cargar los clientes",
                                style = MaterialTheme.typography.titleMedium,
                                color = colors.danger,
                            )
                            Text(
                                text = viewModel.error.orEmpty(),
                                style = MaterialTheme.typography.bodySmall,
                                color = colors.mutedForeground,
                            )
                            BodoquePrimaryButton(
                                text = "Reintentar",
                                onClick = viewModel::refresh,
                                modifier = Modifier.fillMaxWidth(),
                            )
                        }
                    }
                }
            } else if (filtered.isEmpty()) {
                item {
                    BodoqueCard {
                        Column(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Text(
                                text = if (hasQuery) "Sin coincidencias" else "Aún no hay clientes",
                                style = MaterialTheme.typography.titleMedium,
                                color = colors.titleForeground,
                            )
                            Text(
                                text = if (hasQuery) {
                                    "Prueba otro término o limpia la búsqueda."
                                } else {
                                    "Crea tu primer cliente con el botón +."
                                },
                                style = MaterialTheme.typography.bodySmall,
                                color = colors.mutedForeground,
                            )
                            Spacer(modifier = Modifier.height(4.dp))
                            BodoquePrimaryButton(
                                text = if (hasQuery) "Limpiar búsqueda" else "Nuevo cliente",
                                onClick = {
                                    if (hasQuery) viewModel.onQueryChange("") else viewModel.openCreateForm()
                                },
                            )
                        }
                    }
                }
            } else {
                items(
                    items = filtered,
                    key = { it.id },
                ) { customer ->
                    CustomerCard(
                        customer = customer,
                        onClick = { onOpenCustomer(customer.id) },
                        onCall = customer.phone?.let { phone -> { placeCall(phone) } },
                        onTravel = { viewModel.openTravelChooser(customer) },
                    )
                }
            }
        }
    }

    viewModel.formState?.let { form ->
        CustomerFormSheet(
            form = form,
            locationHelper = viewModel.locationHelper,
            onUpdate = viewModel::updateForm,
            onCaptureLocation = viewModel::captureLocationForForm,
            onClearLocation = viewModel::clearLocationInForm,
            onLocationPermissionDenied = viewModel::notifyLocationDenied,
            onSubmit = viewModel::submitForm,
            onDismiss = viewModel::closeForm,
        )
    }

    viewModel.travelDestination?.let { dest ->
        NavigationChooserSheet(
            destination = dest,
            onDismiss = viewModel::closeTravelChooser,
            onError = viewModel::notifyError,
        )
    }
}
