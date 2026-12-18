package dev.moicr.bodoque

import dev.moicr.bodoque.data.api.ApiResult
import dev.moicr.bodoque.data.api.DashboardInvoiceItem
import dev.moicr.bodoque.data.api.DashboardPaymentItem
import dev.moicr.bodoque.data.api.DashboardPurchaseItem
import dev.moicr.bodoque.data.api.DashboardResponse
import dev.moicr.bodoque.data.store.DashboardStore
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class DashboardStoreTest {
    private val json = Json { ignoreUnknownKeys = true }

    @Test
    fun caches_until_invalidated_or_forced_and_clears() = runTest {
        var calls = 0
        val store = DashboardStore {
            calls += 1
            ApiResult.Success(
                DashboardResponse(
                    recentPurchases = listOf(
                        DashboardPurchaseItem(
                            id = "p-$calls",
                            customerId = "c-1",
                            customerName = "Ana Pérez",
                            description = "Bolso",
                        ),
                    ),
                ),
            )
        }

        assertFalse(store.state.value.isFresh)

        val first = store.load()
        assertTrue(first is ApiResult.Success)
        assertEquals(1, calls)
        assertTrue(store.state.value.isFresh)
        assertEquals("p-1", store.state.value.data.recentPurchases.first().id)

        val cached = store.load()
        assertTrue(cached is ApiResult.Success)
        assertEquals(1, calls)

        store.invalidate()
        assertTrue(store.state.value.loaded)
        assertFalse(store.state.value.isFresh)

        val reloaded = store.load()
        assertTrue(reloaded is ApiResult.Success)
        assertEquals(2, calls)
        assertTrue(store.state.value.isFresh)
        assertEquals("p-2", store.state.value.data.recentPurchases.first().id)

        val forced = store.load(forceRefresh = true)
        assertTrue(forced is ApiResult.Success)
        assertEquals(3, calls)

        store.clear()
        assertFalse(store.state.value.loaded)
        assertFalse(store.state.value.isFresh)
        assertTrue(store.state.value.data.recentPurchases.isEmpty())
    }

    @Test
    fun deserializes_dashboard_response_with_optional_fields() {
        val raw = """
            {
              "recentPurchases": [],
              "completedOrders": [],
              "recentInvoices": [{
                "id": "inv-1",
                "invoiceNumber": 12,
                "customerId": "c-1",
                "customerName": "Ana",
                "status": "partial",
                "total": "10000.00",
                "paidAmount": "2500.00",
                "remainingAmount": "7500.00",
                "itemsCount": 2
              }],
              "recentPayments": [{
                "id": "pay-1",
                "customerId": "c-1",
                "customerName": "Ana",
                "invoiceId": null,
                "invoiceNumber": null,
                "invoiceItemId": "p-9",
                "itemDescription": "Bolso negro",
                "amount": "2500.00",
                "method": "sinpe",
                "paidAt": "2026-12-16T10:00:00.000Z"
              }]
            }
        """.trimIndent()

        val decoded = json.decodeFromString<DashboardResponse>(raw)
        assertEquals(1, decoded.recentInvoices.size)
        assertEquals(DashboardInvoiceItem::class, decoded.recentInvoices.first()::class)
        assertEquals(1, decoded.recentPayments.size)
        assertEquals(DashboardPaymentItem::class, decoded.recentPayments.first()::class)
        assertEquals("Bolso negro", decoded.recentPayments.first().itemDescription)
    }
}
