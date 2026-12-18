package dev.moicr.bodoque.data.api

import kotlinx.serialization.Serializable

@Serializable
data class DashboardPurchaseItem(
    val id: String,
    val customerId: String,
    val customerName: String,
    val description: String,
    val productCode: String? = null,
    val variantLabel: String? = null,
    val quantity: Int = 1,
    val lineTotal: String = "0.00",
    val paidAmount: String = "0.00",
    val remainingAmount: String = "0.00",
    val paymentStatus: String = "pending",
    val isDelivered: Boolean = false,
    val purchasedAt: String = "",
    val deliveredAt: String? = null,
    val invoiceNumber: Int? = null,
)

@Serializable
data class DashboardInvoiceItem(
    val id: String,
    val invoiceNumber: Int,
    val customerId: String,
    val customerName: String,
    val periodName: String? = null,
    val issueDate: String = "",
    val dueDate: String = "",
    val status: String = "pending",
    val total: String = "0.00",
    val paidAmount: String = "0.00",
    val remainingAmount: String = "0.00",
    val itemsCount: Long = 0L,
)

@Serializable
data class DashboardPaymentItem(
    val id: String,
    val customerId: String? = null,
    val customerName: String = "Cliente",
    val invoiceId: String? = null,
    val invoiceNumber: Int? = null,
    val invoiceItemId: String? = null,
    val itemDescription: String? = null,
    val amount: String = "0.00",
    val method: String = "other",
    val reference: String? = null,
    val notes: String? = null,
    val paidAt: String = "",
)

@Serializable
data class DashboardResponse(
    val recentPurchases: List<DashboardPurchaseItem> = emptyList(),
    val completedOrders: List<DashboardPurchaseItem> = emptyList(),
    val recentInvoices: List<DashboardInvoiceItem> = emptyList(),
    val recentPayments: List<DashboardPaymentItem> = emptyList(),
)

class DashboardApi(private val api: ApiClient) {
    suspend fun fetchDashboard(): ApiResult<DashboardResponse> {
        return try {
            val res = api.get("/dashboard")
            api.decodeOrError(res, "No se pudo cargar el inicio")
        } catch (err: Exception) {
            ApiResult.Failure("Error de conexión: ${err.message ?: "desconocido"}")
        }
    }
}
