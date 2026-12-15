package dev.moicr.bodoque.ui.screens.customerdetail

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.moicr.bodoque.R
import dev.moicr.bodoque.ui.components.BodoqueCard
import dev.moicr.bodoque.ui.components.BodoqueCardSkeletonList
import dev.moicr.bodoque.ui.components.BodoqueIconButton
import dev.moicr.bodoque.ui.components.BodoquePrimaryButton
import dev.moicr.bodoque.ui.components.NavigationChooserSheet
import dev.moicr.bodoque.ui.components.rememberLocationAction
import dev.moicr.bodoque.ui.components.rememberPhoneCallAction
import dev.moicr.bodoque.ui.screens.customers.CustomerFormSheet
import dev.moicr.bodoque.ui.theme.BodoqueTheme

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun CustomerDetailScreen(
    viewModel: CustomerDetailViewModel,
    activeTab: CustomerTab,
    onSelectTab: (CustomerTab) -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = BodoqueTheme.colors
    val detail by viewModel.detail.collectAsStateWithLifecycle()
    val catalog by viewModel.productsCatalog.collectAsStateWithLifecycle()

    val requestCaptureAndSaveLocation = rememberLocationAction(
        locationHelper = viewModel.locationHelper,
        onPermissionDenied = viewModel::notifyLocationDenied,
        onGranted = viewModel::captureAndSaveLocation,
    )
    val placeCall = rememberPhoneCallAction(onCallError = viewModel::notifyActionError)

    Column(
        modifier = modifier
            .fillMaxSize()
            .background(colors.background)
            .statusBarsPadding(),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 18.dp, vertical = 14.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = detail?.customer?.name ?: "Cliente",
                    style = MaterialTheme.typography.headlineMedium,
                    color = colors.titleForeground,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Text(
                    text = activeTab.label,
                    style = MaterialTheme.typography.bodySmall,
                    color = colors.mutedForeground,
                )
            }

            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                BodoqueIconButton(
                    iconRes = R.drawable.ic_rotate_ccw,
                    contentDescription = "Actualizar cliente",
                    onClick = viewModel::refresh,
                    enabled = !viewModel.loading && !viewModel.refreshing,
                    size = 40.dp,
                )
                BodoqueIconButton(
                    iconRes = R.drawable.ic_pencil,
                    contentDescription = "Editar cliente",
                    onClick = viewModel::openEditCustomer,
                    enabled = detail != null,
                    primary = true,
                    size = 40.dp,
                )
            }
        }

        PullToRefreshBox(
            isRefreshing = viewModel.refreshing,
            onRefresh = viewModel::refresh,
            modifier = Modifier
                .fillMaxWidth()
                .weight(1f),
        ) {
            val currentDetail = detail
            if (viewModel.loading && currentDetail == null) {
                BodoqueCardSkeletonList(
                    count = 3,
                    modifier = Modifier.padding(horizontal = 18.dp),
                )
            } else if (viewModel.error != null && currentDetail == null) {
                BodoqueCard(modifier = Modifier.padding(horizontal = 18.dp)) {
                    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Text(
                            text = "No se pudo cargar el cliente",
                            style = MaterialTheme.typography.titleMedium,
                            color = colors.danger,
                        )
                        Text(
                            text = viewModel.error.orEmpty(),
                            style = MaterialTheme.typography.bodySmall,
                            color = colors.mutedForeground,
                        )
                        Spacer(modifier = Modifier.height(4.dp))
                        BodoquePrimaryButton(
                            text = "Reintentar",
                            onClick = viewModel::refresh,
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                }
            } else if (currentDetail != null) {
                AnimatedContent(
                    targetState = activeTab,
                    transitionSpec = { fadeIn(tween(170)) togetherWith fadeOut(tween(130)) },
                    label = "customer_detail_tab",
                ) { tab ->
                    when (tab) {
                        CustomerTab.Overview -> OverviewTab(
                            detail = currentDetail,
                            locationBusy = viewModel.locationBusy,
                            activeToggleBusy = viewModel.activeToggleBusy,
                            onCallCustomer = placeCall,
                            onCaptureLocation = requestCaptureAndSaveLocation,
                            onClearLocation = viewModel::clearSavedLocation,
                            onTravel = viewModel::openTravel,
                            onToggleActive = viewModel::toggleCustomerActive,
                            onGoPurchases = { onSelectTab(CustomerTab.Purchases) },
                            onGoInvoices = { onSelectTab(CustomerTab.Invoices) },
                        )
                        CustomerTab.Purchases -> PurchasesTab(
                            detail = currentDetail,
                            busyPurchaseId = viewModel.purchaseBusyId,
                            onAddPurchase = viewModel::openPurchaseForm,
                            onPayPurchase = viewModel::openPurchasePayment,
                            onMarkPurchasePaid = viewModel::markPurchasePaid,
                            onToggleDelivered = viewModel::toggleDelivered,
                            onDeletePurchase = viewModel::deletePurchase,
                        )
                        CustomerTab.Invoices -> InvoicesTab(
                            detail = currentDetail,
                            busyInvoiceId = viewModel.invoiceBusyId,
                            onGenerateInvoice = viewModel::openGenerateInvoiceForm,
                            onPayInvoice = viewModel::openInvoicePayment,
                            onMarkPaid = viewModel::markInvoicePaid,
                            onDownloadPdf = viewModel::downloadInvoicePdf,
                            onPrintPdf = viewModel::printInvoicePdf,
                            onSharePdf = viewModel::shareInvoicePdf,
                        )
                    }
                }
            }
        }
    }

    viewModel.editCustomerForm?.let { form ->
        CustomerFormSheet(
            form = form,
            locationHelper = viewModel.locationHelper,
            onUpdate = viewModel::updateEditCustomer,
            onCaptureLocation = viewModel::captureEditFormLocation,
            onClearLocation = viewModel::clearEditFormLocation,
            onLocationPermissionDenied = viewModel::notifyLocationDenied,
            onSubmit = viewModel::submitEditCustomer,
            onDismiss = viewModel::closeEditCustomer,
        )
    }

    viewModel.purchaseForm?.let { form ->
        PurchaseFormSheet(
            form = form,
            activeProducts = catalog.products.filter { it.isActive },
            productsLoading = viewModel.productsLoading,
            onSelectProduct = viewModel::selectProductForPurchase,
            onUpdate = viewModel::updatePurchaseForm,
            onSubmit = viewModel::submitPurchase,
            onDismiss = viewModel::closePurchaseForm,
        )
    }

    viewModel.paymentForm?.let { form ->
        PaymentSheet(
            form = form,
            onUpdate = viewModel::updatePaymentForm,
            onSubmit = viewModel::submitPayment,
            onDismiss = viewModel::closePaymentForm,
        )
    }

    viewModel.generateInvoiceForm?.let { form ->
        GenerateCustomerInvoiceSheet(
            form = form,
            onUpdate = viewModel::updateGenerateInvoiceForm,
            onSubmit = viewModel::submitGenerateInvoice,
            onDismiss = viewModel::closeGenerateInvoiceForm,
        )
    }

    viewModel.travelDestination?.let { dest ->
        NavigationChooserSheet(
            destination = dest,
            onDismiss = viewModel::closeTravel,
            onError = viewModel::notifyActionError,
        )
    }
}
