package dev.moicr.bodoque.data.store

import dev.moicr.bodoque.data.api.ApiResult
import dev.moicr.bodoque.data.api.BillingApi
import dev.moicr.bodoque.data.api.Customer
import dev.moicr.bodoque.data.api.CustomerInvoice
import dev.moicr.bodoque.data.api.CustomersApi
import dev.moicr.bodoque.data.api.InvoicesSummary
import dev.moicr.bodoque.data.api.PurchaseItem
import dev.moicr.bodoque.data.api.PurchaseSummary
import kotlinx.coroutines.async
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import java.util.Locale

data class CachedCustomerDetail(
    val customer: Customer,
    val purchases: List<PurchaseItem> = emptyList(),
    val purchaseSummary: PurchaseSummary = PurchaseSummary(),
    val invoices: List<CustomerInvoice> = emptyList(),
    val invoiceSummary: InvoicesSummary = InvoicesSummary(),
    val purchasesLoaded: Boolean = false,
    val invoicesLoaded: Boolean = false,
)

data class CustomerListState(
    val customers: List<Customer> = emptyList(),
    val activeLoaded: Boolean = false,
    val allLoaded: Boolean = false,
)

class CustomerStore(
    private val customersApi: CustomersApi,
    private val billingApi: BillingApi,
) {
    private val _listState = MutableStateFlow(CustomerListState())
    val listState: StateFlow<CustomerListState> = _listState.asStateFlow()

    private val _details = MutableStateFlow<Map<String, CachedCustomerDetail>>(emptyMap())
    val details: StateFlow<Map<String, CachedCustomerDetail>> = _details.asStateFlow()

    suspend fun loadCustomers(
        includeInactive: Boolean,
        forceRefresh: Boolean = false,
    ): ApiResult<List<Customer>> {
        val current = _listState.value
        val hasCache = if (includeInactive) current.allLoaded else current.activeLoaded
        if (!forceRefresh && hasCache) {
            return ApiResult.Success(filterByActive(current.customers, includeInactive))
        }

        return when (val res = customersApi.listCustomers(query = "", includeInactive = includeInactive)) {
            is ApiResult.Success -> {
                val fetched = res.data
                _listState.update { prev ->
                    if (includeInactive) {
                        prev.copy(
                            customers = fetched,
                            activeLoaded = true,
                            allLoaded = true,
                        )
                    } else {
                        val existingInactive = prev.customers.filter { !it.isActive }
                        val merged = if (prev.allLoaded) fetched + existingInactive else fetched
                        prev.copy(
                            customers = merged,
                            activeLoaded = true,
                        )
                    }
                }
                fetched.forEach { customer ->
                    _details.update { map ->
                        val prevDetail = map[customer.id]
                        if (prevDetail != null) {
                            map + (customer.id to prevDetail.copy(customer = customer))
                        } else {
                            map
                        }
                    }
                }
                ApiResult.Success(fetched)
            }
            is ApiResult.Failure -> res
        }
    }

    suspend fun loadDetail(
        customerId: String,
        forceRefresh: Boolean = false,
    ): ApiResult<CachedCustomerDetail> {
        val cached = _details.value[customerId]
        if (!forceRefresh && cached != null && cached.purchasesLoaded && cached.invoicesLoaded) {
            return ApiResult.Success(cached)
        }

        return coroutineScope {
            val custDeferred = async {
                val fromList = _listState.value.customers.firstOrNull { it.id == customerId }
                if (!forceRefresh && fromList != null) {
                    ApiResult.Success(fromList)
                } else {
                    customersApi.getCustomer(customerId)
                }
            }
            val purchasesDeferred = async { billingApi.listCustomerPurchases(customerId) }
            val invoicesDeferred = async { billingApi.listCustomerInvoices(customerId) }

            val custRes = custDeferred.await()
            val purchasesRes = purchasesDeferred.await()
            val invoicesRes = invoicesDeferred.await()

            val customer = when (custRes) {
                is ApiResult.Success -> custRes.data
                is ApiResult.Failure -> return@coroutineScope custRes
            }
            val purchasesData = when (purchasesRes) {
                is ApiResult.Success -> purchasesRes.data
                is ApiResult.Failure -> return@coroutineScope purchasesRes
            }
            val invoicesData = when (invoicesRes) {
                is ApiResult.Success -> invoicesRes.data
                is ApiResult.Failure -> return@coroutineScope invoicesRes
            }

            val detail = CachedCustomerDetail(
                customer = customer,
                purchases = purchasesData.purchases,
                purchaseSummary = purchasesData.summary,
                invoices = invoicesData.invoices,
                invoiceSummary = invoicesData.summary,
                purchasesLoaded = true,
                invoicesLoaded = true,
            )
            _details.update { it + (customerId to detail) }
            upsertCustomerInList(customer)
            ApiResult.Success(detail)
        }
    }

    suspend fun refreshPurchases(customerId: String): ApiResult<CachedCustomerDetail> {
        return when (val res = billingApi.listCustomerPurchases(customerId)) {
            is ApiResult.Success -> {
                var updated: CachedCustomerDetail? = null
                _details.update { map ->
                    val existing = map[customerId] ?: return@update map
                    val next = existing.copy(
                        purchases = res.data.purchases,
                        purchaseSummary = res.data.summary,
                        purchasesLoaded = true,
                    )
                    updated = next
                    map + (customerId to next)
                }
                updated?.let { ApiResult.Success(it) }
                    ?: loadDetail(customerId, forceRefresh = true)
            }
            is ApiResult.Failure -> res
        }
    }

    suspend fun refreshCustomerAndSummary(customerId: String) {
        when (val res = customersApi.getCustomer(customerId)) {
            is ApiResult.Success -> upsertCustomer(res.data)
            is ApiResult.Failure -> {}
        }
    }

    fun upsertCustomer(customer: Customer) {
        upsertCustomerInList(customer)
        _details.update { map ->
            val existing = map[customer.id]
            if (existing != null) {
                map + (customer.id to existing.copy(customer = customer))
            } else {
                map
            }
        }
    }

    fun upsertPurchase(customerId: String, item: PurchaseItem) {
        _details.update { map ->
            val existing = map[customerId] ?: return@update map
            val idx = existing.purchases.indexOfFirst { it.id == item.id }
            val nextPurchases = if (idx >= 0) {
                existing.purchases.toMutableList().apply { set(idx, item) }
            } else {
                listOf(item) + existing.purchases
            }
            map + (customerId to existing.copy(
                purchases = nextPurchases,
                purchaseSummary = recomputePurchaseSummary(nextPurchases),
            ))
        }
    }

    fun removePurchase(customerId: String, purchaseId: String) {
        _details.update { map ->
            val existing = map[customerId] ?: return@update map
            val nextPurchases = existing.purchases.filterNot { it.id == purchaseId }
            map + (customerId to existing.copy(
                purchases = nextPurchases,
                purchaseSummary = recomputePurchaseSummary(nextPurchases),
            ))
        }
    }

    fun upsertInvoice(customerId: String, invoice: CustomerInvoice) {
        _details.update { map ->
            val existing = map[customerId] ?: return@update map
            val idx = existing.invoices.indexOfFirst { it.id == invoice.id }
            val nextInvoices = if (idx >= 0) {
                existing.invoices.toMutableList().apply { set(idx, invoice) }
            } else {
                listOf(invoice) + existing.invoices
            }
            val itemById = invoice.items.associateBy { it.id }
            val nextPurchases = existing.purchases.map { purchase ->
                itemById[purchase.id] ?: purchase
            }
            map + (customerId to existing.copy(
                invoices = nextInvoices,
                purchases = nextPurchases,
                purchaseSummary = recomputePurchaseSummary(nextPurchases),
            ))
        }
    }

    fun invalidateDetail(customerId: String) {
        _details.update { it - customerId }
    }

    fun invalidateAllDetails() {
        _details.value = emptyMap()
        _listState.update { it.copy(activeLoaded = false, allLoaded = false) }
    }

    fun clear() {
        _listState.value = CustomerListState()
        _details.value = emptyMap()
    }

    private fun upsertCustomerInList(customer: Customer) {
        _listState.update { state ->
            val idx = state.customers.indexOfFirst { it.id == customer.id }
            val next = if (idx >= 0) {
                state.customers.toMutableList().apply { set(idx, customer) }
            } else if (state.activeLoaded || state.allLoaded) {
                listOf(customer) + state.customers
            } else {
                state.customers
            }
            state.copy(customers = next)
        }
    }

    private fun filterByActive(list: List<Customer>, includeInactive: Boolean): List<Customer> {
        return if (includeInactive) list else list.filter { it.isActive }
    }

    private fun recomputePurchaseSummary(purchases: List<PurchaseItem>): PurchaseSummary {
        var uninvoicedCount = 0L
        var uninvoicedTotal = 0.0
        for (p in purchases) {
            if (p.invoiceId == null) {
                uninvoicedCount += 1L
                uninvoicedTotal += p.lineTotal.toDoubleOrNull() ?: 0.0
            }
        }
        return PurchaseSummary(
            totalCount = purchases.size.toLong(),
            uninvoicedCount = uninvoicedCount,
            uninvoicedTotal = String.format(Locale.US, "%.2f", uninvoicedTotal),
        )
    }
}
