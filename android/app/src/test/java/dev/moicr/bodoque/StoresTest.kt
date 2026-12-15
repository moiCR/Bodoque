package dev.moicr.bodoque

import dev.moicr.bodoque.data.api.ApiClient
import dev.moicr.bodoque.data.api.BillingApi
import dev.moicr.bodoque.data.api.Customer
import dev.moicr.bodoque.data.api.CustomersApi
import dev.moicr.bodoque.data.api.GlobalInvoice
import dev.moicr.bodoque.data.api.GlobalInvoiceBatch
import dev.moicr.bodoque.data.api.InvoicesApi
import dev.moicr.bodoque.data.api.Product
import dev.moicr.bodoque.data.api.ProductsApi
import dev.moicr.bodoque.data.store.CustomerStore
import dev.moicr.bodoque.data.store.InvoiceStore
import dev.moicr.bodoque.data.store.ProductStore
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class StoresTest {
    private val api = ApiClient(baseUrl = "http://localhost:3000")

    @Test
    fun productAndCustomerAndInvoiceStoresSyncAndClear() {
        val productStore = ProductStore(ProductsApi(api))
        val prod = Product(
            id = "p1",
            code = "XAC-1",
            name = "Bolso #20",
            color = "Negro",
            defaultPrice = "5700.00",
            isActive = true,
        )
        productStore.upsert(prod)
        assertEquals(1, productStore.state.value.products.size)
        productStore.clear()
        assertTrue(productStore.state.value.products.isEmpty())

        val customerStore = CustomerStore(CustomersApi(api), BillingApi(api))
        customerStore.upsertCustomer(Customer(id = "c1", name = "María"))
        assertTrue(customerStore.listState.value.customers.isEmpty())
        customerStore.clear()
        assertTrue(customerStore.details.value.isEmpty())

        val invoiceStore = InvoiceStore(InvoicesApi(api))
        val batch = GlobalInvoiceBatch(
            id = "b1",
            name = "Corte Test",
            invoicesCount = 1,
            itemsCount = 1,
            pendingCount = 1,
            totalAmount = "5700.00",
            paidAmount = "0.00",
            remainingAmount = "5700.00",
        )
        val inv = GlobalInvoice(
            id = "i1",
            invoiceNumber = 1,
            customerId = "c1",
            customerName = "María",
            periodId = "b1",
            issueDate = "2026-12-15",
            dueDate = "2026-12-22",
            status = "pending",
            subtotal = "5700.00",
            shippingCost = "0.00",
            discount = "0.00",
            total = "5700.00",
            paidAmount = "0.00",
            remainingAmount = "5700.00",
            itemsCount = 1,
        )
        invoiceStore.applyGeneratedBatch(batch, listOf(inv))
        assertEquals(1, invoiceStore.state.value.batches.size)
        assertEquals(1, invoiceStore.state.value.invoices.size)
        invoiceStore.clear()
        assertTrue(invoiceStore.state.value.batches.isEmpty())
    }
}
