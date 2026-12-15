package dev.moicr.bodoque.data.api

import kotlinx.serialization.Serializable
import java.net.URLEncoder

@Serializable
data class GlobalInvoiceBatch(
    val id: String,
    val name: String,
    val startDate: String? = null,
    val endDate: String? = null,
    val defaultIssueDate: String? = null,
    val defaultDueDate: String? = null,
    val pdfKey: String? = null,
    val isClosed: Boolean = false,
    val invoicesCount: Int = 0,
    val itemsCount: Long = 0L,
    val paidCount: Int = 0,
    val partialCount: Int = 0,
    val pendingCount: Int = 0,
    val totalAmount: String = "0",
    val paidAmount: String = "0",
    val remainingAmount: String = "0",
)

@Serializable
data class GlobalInvoice(
    val id: String,
    val invoiceNumber: Int,
    val customerId: String,
    val customerName: String,
    val customerPhone: String? = null,
    val customerAddress: String? = null,
    val periodId: String? = null,
    val periodName: String? = null,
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
data class GlobalInvoicesSummary(
    val totalBatches: Int = 0,
    val totalInvoices: Int = 0,
    val paidCount: Int = 0,
    val partialCount: Int = 0,
    val pendingCount: Int = 0,
    val totalAmount: String = "0",
    val paidAmount: String = "0",
    val remainingAmount: String = "0",
    val pendingCustomersCount: Int = 0,
    val pendingItemsCount: Long = 0L,
    val pendingTotal: String = "0",
)

@Serializable
data class GlobalInvoicesResponse(
    val batches: List<GlobalInvoiceBatch>,
    val invoices: List<GlobalInvoice>,
    val summary: GlobalInvoicesSummary = GlobalInvoicesSummary(),
)

@Serializable
data class GlobalPreviewCustomer(
    val customerId: String,
    val customerName: String,
    val customerAddress: String? = null,
    val lastInvoiceIssueDate: String? = null,
    val periodStart: String,
    val itemsCount: Long = 0L,
    val purchasesCount: Int = 0,
    val subtotal: String,
    val shippingCost: String,
    val total: String,
    val prepaidAmount: String,
    val remainingAmount: String,
)

@Serializable
data class GlobalPreviewSummary(
    val customersCount: Int = 0,
    val itemsCount: Long = 0L,
    val total: String = "0",
)

@Serializable
data class GlobalPreviewResponse(
    val issueDate: String,
    val dueDate: String,
    val suggestedName: String,
    val customers: List<GlobalPreviewCustomer>,
    val summary: GlobalPreviewSummary = GlobalPreviewSummary(),
)

@Serializable
data class GenerateGlobalBatchPayload(
    val name: String? = null,
    val issueDate: String,
    val dueDate: String,
    val customerIds: List<String>? = null,
    val notes: String? = null,
)

@Serializable
data class GenerateGlobalBatchResponse(
    val batch: GlobalInvoiceBatch,
    val invoices: List<GlobalInvoice>,
)

class InvoicesApi(private val api: ApiClient) {
    suspend fun fetchGlobalInvoices(): ApiResult<GlobalInvoicesResponse> {
        return try {
            val res = api.get("/invoices/global")
            api.decodeOrError(res, "No se pudieron cargar las facturas")
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun previewGlobalInvoices(issueDate: String): ApiResult<GlobalPreviewResponse> {
        return try {
            val trimmed = issueDate.trim()
            val path = if (trimmed.isEmpty()) {
                "/invoices/global/preview"
            } else {
                "/invoices/global/preview?issueDate=${URLEncoder.encode(trimmed, "UTF-8")}"
            }
            val res = api.get(path)
            api.decodeOrError(res, "No se pudo cargar la vista previa")
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun generateGlobalBatch(
        payload: GenerateGlobalBatchPayload,
    ): ApiResult<GenerateGlobalBatchResponse> {
        return try {
            val res = api.postJson("/invoices/global/generate", payload)
            api.decodeOrError(res, "No se pudo generar el corte global")
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    suspend fun downloadBatchPdf(batchId: String): ApiResult<ByteArray> {
        return try {
            val res = api.get("/invoices/batches/$batchId/pdf")
            if (res.isSuccess) {
                ApiResult.Success(res.body)
            } else {
                ApiResult.Failure(api.extractError(res, "No se pudo descargar el PDF del lote"), res.statusCode)
            }
        } catch (e: Exception) {
            ApiResult.Failure(ApiClient.formatConnectionError(e))
        }
    }

    companion object {
        fun sanitizeBatchFilename(batchName: String): String {
            val clean = batchName.map { ch ->
                if (ch.isLetterOrDigit() && ch.code < 128 || ch == '-' || ch == '_') ch else '-'
            }.joinToString("").trim('-')
            return if (clean.isEmpty()) "Facturas-Lote.pdf" else "Facturas-$clean.pdf"
        }

        fun invoiceFilename(invoiceNumber: Int): String = "Factura-Bodoque-$invoiceNumber.pdf"
    }
}
