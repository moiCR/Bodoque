package dev.moicr.bodoque.ui.screens.home

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.moicr.bodoque.R
import dev.moicr.bodoque.data.api.AuthUser
import dev.moicr.bodoque.ui.components.BodoqueCard
import dev.moicr.bodoque.ui.theme.BodoqueTheme

@Composable
fun HomeScreen(
    user: AuthUser,
    viewModel: HomeViewModel,
    onOpenCustomer: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = BodoqueTheme.colors
    val storeState by viewModel.dashboardState.collectAsStateWithLifecycle()
    val data = storeState.data
    val isInitialLoading = viewModel.loading && !storeState.loaded
    val isBusy = viewModel.loading || viewModel.refreshing

    LaunchedEffect(Unit) {
        viewModel.refreshIfStale()
    }

    LazyColumn(
        modifier = modifier
            .fillMaxSize()
            .background(colors.background)
            .statusBarsPadding(),
        contentPadding = PaddingValues(
            start = 20.dp,
            end = 20.dp,
            top = 20.dp,
            bottom = 112.dp,
        ),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        item {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    Text(
                        text = "Inicio",
                        style = MaterialTheme.typography.headlineMedium,
                        color = colors.titleForeground,
                    )
                    Text(
                        text = "Hola, ${user.displayName()}",
                        style = MaterialTheme.typography.bodyMedium,
                        color = colors.mutedForeground,
                    )
                }

                Box(
                    modifier = Modifier
                        .size(40.dp)
                        .clip(CircleShape)
                        .background(colors.surface)
                        .border(1.dp, colors.cardBorder, CircleShape)
                        .clickable(enabled = !isBusy) { viewModel.refresh() },
                    contentAlignment = Alignment.Center,
                ) {
                    if (isBusy) {
                        CircularProgressIndicator(
                            modifier = Modifier.size(16.dp),
                            strokeWidth = 2.dp,
                            color = colors.accent,
                        )
                    } else {
                        Icon(
                            painter = painterResource(R.drawable.ic_rotate_ccw),
                            contentDescription = "Actualizar inicio",
                            tint = colors.titleForeground,
                            modifier = Modifier.size(18.dp),
                        )
                    }
                }
            }
        }

        if (!storeState.loaded && viewModel.error != null) {
            item {
                BodoqueCard {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Column(
                            modifier = Modifier
                                .weight(1f)
                                .padding(end = 12.dp),
                            verticalArrangement = Arrangement.spacedBy(3.dp),
                        ) {
                            Text(
                                text = "No se pudo cargar el inicio",
                                style = MaterialTheme.typography.titleSmall,
                                fontWeight = FontWeight.SemiBold,
                                color = colors.danger,
                            )
                            Text(
                                text = viewModel.error.orEmpty(),
                                style = MaterialTheme.typography.bodySmall,
                                color = colors.mutedForeground,
                            )
                        }

                        Box(
                            modifier = Modifier
                                .clip(RoundedCornerShape(999.dp))
                                .background(colors.accent.copy(alpha = 0.16f))
                                .clickable { viewModel.refresh() }
                                .padding(horizontal = 14.dp, vertical = 8.dp),
                        ) {
                            Text(
                                text = "Reintentar",
                                style = MaterialTheme.typography.labelMedium,
                                fontWeight = FontWeight.SemiBold,
                                color = colors.accent,
                            )
                        }
                    }
                }
            }
        }

        if (isInitialLoading) {
            items(4) {
                DashboardSkeletonCard()
            }
        } else {
            item {
                DashboardPurchasesCard(
                    title = "Últimas 5 compras",
                    iconRes = R.drawable.ic_package,
                    iconTint = colors.accent,
                    items = data.recentPurchases,
                    completedMode = false,
                    emptyText = "Sin compras recientes",
                    onOpenCustomer = onOpenCustomer,
                )
            }

            item {
                DashboardPurchasesCard(
                    title = "Últimos 5 pedidos completados",
                    iconRes = R.drawable.ic_check,
                    iconTint = colors.success,
                    items = data.completedOrders,
                    completedMode = true,
                    emptyText = "Sin pedidos entregados aún",
                    onOpenCustomer = onOpenCustomer,
                )
            }

            item {
                DashboardInvoicesCard(
                    invoices = data.recentInvoices,
                    onOpenCustomer = onOpenCustomer,
                )
            }

            item {
                DashboardPaymentsCard(
                    payments = data.recentPayments,
                    onOpenCustomer = onOpenCustomer,
                )
            }
        }
    }
}
