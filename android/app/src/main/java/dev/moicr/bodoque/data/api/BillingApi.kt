package dev.moicr.bodoque.data.api

import kotlinx.serialization.Serializable

@Serializable
data class PurchaseItem(
    val id: String,
    val customerId: String,
    val invoiceId: String? = null,
    val invoiceNumber: Int? = null,
    val invoiceStatus: String? = null,
    val productId: String? = null,
    val purchasedAt: String,
    val position: Int = 0,
    val quantity: Int = 1,
    val description: String,
    val productCode: String? = null,
    val variantLabel: String? = null,
    val note: String? = null,
    val unitPrice: String,
    val lineTotal: String,
    val isDelivered: Boolean = false,
    val deliveredAt: String? = null,
    val paidAmount: String = "0",
    val remainingAmount: String = "0",
    val paymentStatus: String = "pending",
)

@Serializable
data class PurchaseSummary(
    val totalCount: Long = 0L,
    val uninvoicedCount: Long = 0L,
    val uninvoicedTotal: String = "0",
)

@Serializable
data class PurchasesResponse(
    val purchases: List<PurchaseItem>,
    val summary: PurchaseSummary = PurchaseSummary(),
)

@Serializable
data class PurchaseResponse(
    val purchase: PurchaseItem,
)

@Serializable
data class CreatePurchasePayload(
    val productId: String? = null,
    val description: String,
    val productCode: String? = null,
    val variantLabel: String? = null,
    val note: String? = null,
    val quantity: Int,
    val unitPrice: String,
    val purchasedAt: String,
)

@Serializable
data class InvoicePayment(
    val id: String,
    val invoiceId: String,
    val amount: String,
    val method: String = "SINPE",
    val reference: String? = null,
    val paidAt: String,
    val notes: String? = null,
)

@Serializable
data class CustomerInvoice(
    val id: String,
    val invoiceNumber: Int,
    val customerId: String,
    val periodStart: String? = null,
    val issueDate: String,
    val dueDate: String,
    val status: String,
    val subtotal: String,
    val shippingCost: String,
    val discount: String,
    val total: String,
    val paidAmount: String,
    val remainingAmount: String,
    val itemsCount: Long = 0L,
    val pdfKey: String? = null,
    val notes: String? = null,
    val items: List<PurchaseItem> = emptyList(),
    val payments: List<InvoicePayment> = emptyList(),
)

@Serializable
data class InvoicesSummary(
    val totalInvoices: Long = 0L,
    val paidCount: Long = 0L,
    val partialCount: Long = 0L,
    val pendingCount: Long = 0L,
    val uninvoicedCount: Long = 0L,
    val uninvoicedTotal: String = "0",
    val lastInvoiceIssueDate: String? = null,
)

@Serializable
data class CustomerInvoicesResponse(
    val invoices: List<CustomerInvoice>,
    val summary: InvoicesSummary = InvoicesSummary(),
)

@Serializable
data class CustomerInvoiceResponse(
    val invoice: CustomerInvoice,
)

@Serializable
data class GenerateInvoicePayload(
    val issueDate: String,
    val dueDate: String,
    val shippingCost: String? = null,
    val discount: String? = null,
    val notes: String? = null,
)

@Serializable
data class RecordPaymentPayload(
    val amount: String,
    val method: String? = null,
    val reference: String? = null,
    val notes: String? = null,
)

@Serializable
data class UpdatePurchaseDeliveryPayload(
    val isDelivered: Boolean,
)

@Serializable
data class PayPurchasePayload(
    val markFull: Boolean? = null,
    val amount: String? = null,
    val method: String? = null,
    val reference: String? = null,
    val notes: String? = null,
)

class BillingApi(private val api: ApiClient) {
    suspend fun listCustomerPurchases(customerId: String): ApiResult<PurchasesResponse> {
        return try {
            val res = api.get("/customers/$customerId/purchases")
            api.decodeOrError(res, "No se pudieron cargar las compras")
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun createCustomerPurchase(
        customerId: String,
        payload: CreatePurchasePayload,
    ): ApiResult<PurchaseItem> {
        return try {
            val res = api.postJson("/customers/$customerId/purchases", payload)
            when (val decoded = api.decodeOrError<PurchaseResponse>(res, "No se pudo registrar la compra")) {
                is ApiResult.Success -> ApiResult.Success(decoded.data.purchase)
                is ApiResult.Failure -> decoded
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun deleteCustomerPurchase(customerId: String, purchaseId: String): ApiResult<Unit> {
        return try {
            val res = api.delete("/customers/$customerId/purchases/$purchaseId")
            if (res.isSuccess) {
                ApiResult.Success(Unit)
            } else {
                ApiResult.Failure(api.extractError(res, "No se pudo eliminar la compra"), res.statusCode)
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun togglePurchaseDelivered(
        customerId: String,
        purchaseId: String,
        isDelivered: Boolean,
    ): ApiResult<PurchaseItem> {
        return try {
            val res = api.patchJson(
                "/customers/$customerId/purchases/$purchaseId",
                UpdatePurchaseDeliveryPayload(isDelivered = isDelivered),
            )
            when (val decoded = api.decodeOrError<PurchaseResponse>(res, "No se pudo actualizar la entrega")) {
                is ApiResult.Success -> ApiResult.Success(decoded.data.purchase)
                is ApiResult.Failure -> decoded
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun payCustomerPurchase(
        customerId: String,
        purchaseId: String,
        payload: PayPurchasePayload,
    ): ApiResult<PurchaseItem> {
        return try {
            val res = api.postJson("/customers/$customerId/purchases/$purchaseId/pay", payload)
            when (val decoded = api.decodeOrError<PurchaseResponse>(res, "No se pudo registrar el pago")) {
                is ApiResult.Success -> ApiResult.Success(decoded.data.purchase)
                is ApiResult.Failure -> decoded
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun listCustomerInvoices(customerId: String): ApiResult<CustomerInvoicesResponse> {
        return try {
            val res = api.get("/customers/$customerId/invoices")
            api.decodeOrError(res, "No se pudieron cargar las facturas")
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun generateCustomerInvoice(
        customerId: String,
        payload: GenerateInvoicePayload,
    ): ApiResult<CustomerInvoice> {
        return try {
            val res = api.postJson("/customers/$customerId/invoices/generate", payload)
            when (val decoded = api.decodeOrError<CustomerInvoiceResponse>(res, "No se pudo generar la factura")) {
                is ApiResult.Success -> ApiResult.Success(decoded.data.invoice)
                is ApiResult.Failure -> decoded
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun recordInvoicePayment(
        customerId: String,
        invoiceId: String,
        payload: RecordPaymentPayload,
    ): ApiResult<CustomerInvoice> {
        return try {
            val res = api.postJson("/customers/$customerId/invoices/$invoiceId/payments", payload)
            when (val decoded = api.decodeOrError<CustomerInvoiceResponse>(res, "No se pudo registrar el abono")) {
                is ApiResult.Success -> ApiResult.Success(decoded.data.invoice)
                is ApiResult.Failure -> decoded
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun downloadInvoicePdf(customerId: String, invoiceId: String): ApiResult<ByteArray> {
        return try {
            val res = api.get("/customers/$customerId/invoices/$invoiceId/pdf")
            if (res.isSuccess) {
                ApiResult.Success(res.body)
            } else {
                ApiResult.Failure(api.extractError(res, "No se pudo generar el PDF"), res.statusCode)
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }
}
