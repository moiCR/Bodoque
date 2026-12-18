use serde::Deserialize;

use super::ApiClient;

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DashboardPurchaseItem {
    pub id: String,
    pub customer_id: String,
    pub customer_name: String,
    pub description: String,
    #[serde(default)]
    pub product_code: Option<String>,
    #[serde(default)]
    pub variant_label: Option<String>,
    pub quantity: i32,
    pub line_total: String,
    pub paid_amount: String,
    pub remaining_amount: String,
    pub payment_status: String,
    pub is_delivered: bool,
    pub purchased_at: String,
    #[serde(default)]
    pub delivered_at: Option<String>,
    #[serde(default)]
    pub invoice_number: Option<i32>,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DashboardInvoiceItem {
    pub id: String,
    pub invoice_number: i32,
    pub customer_id: String,
    pub customer_name: String,
    #[serde(default)]
    pub period_name: Option<String>,
    pub issue_date: String,
    pub due_date: String,
    pub status: String,
    pub total: String,
    pub paid_amount: String,
    pub remaining_amount: String,
    pub items_count: i64,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DashboardPaymentItem {
    pub id: String,
    #[serde(default)]
    pub customer_id: Option<String>,
    pub customer_name: String,
    #[serde(default)]
    pub invoice_id: Option<String>,
    #[serde(default)]
    pub invoice_number: Option<i32>,
    #[serde(default)]
    pub invoice_item_id: Option<String>,
    #[serde(default)]
    pub item_description: Option<String>,
    pub amount: String,
    pub method: String,
    #[serde(default)]
    pub reference: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    pub paid_at: String,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DashboardData {
    #[serde(default)]
    pub recent_purchases: Vec<DashboardPurchaseItem>,
    #[serde(default)]
    pub completed_orders: Vec<DashboardPurchaseItem>,
    #[serde(default)]
    pub recent_invoices: Vec<DashboardInvoiceItem>,
    #[serde(default)]
    pub recent_payments: Vec<DashboardPaymentItem>,
}

#[derive(Debug, Deserialize)]
struct ApiErrorBody {
    error: Option<String>,
    message: Option<String>,
}

fn extract_error(res: &super::ApiResponse, fallback: &str) -> String {
    if let Ok(parsed) = res.json::<ApiErrorBody>() {
        if let Some(err) = parsed.error.filter(|s| !s.trim().is_empty()) {
            return err;
        }
        if let Some(msg) = parsed.message.filter(|s| !s.trim().is_empty()) {
            return msg;
        }
    }
    format!("{fallback} (HTTP {})", res.status().as_u16())
}

pub async fn fetch_dashboard(api: &ApiClient) -> Result<DashboardData, String> {
    let res = api
        .get("/dashboard")
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(&res, "No se pudo cargar el inicio"));
    }
    res.json::<DashboardData>()
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

#[cfg(test)]
mod tests {
    use super::DashboardData;

    #[test]
    fn deserializes_dashboard_payload() {
        let json = r#"{
            "recentPurchases": [{
                "id": "p-1",
                "customerId": "c-1",
                "customerName": "Ana Pérez",
                "description": "Bolso negro",
                "productCode": "B-01",
                "variantLabel": "Negro",
                "quantity": 2,
                "lineTotal": "12000.00",
                "paidAmount": "4000.00",
                "remainingAmount": "8000.00",
                "paymentStatus": "partial",
                "isDelivered": false,
                "purchasedAt": "2026-12-15",
                "deliveredAt": null,
                "invoiceNumber": 42
            }],
            "completedOrders": [],
            "recentInvoices": [{
                "id": "inv-1",
                "invoiceNumber": 42,
                "customerId": "c-1",
                "customerName": "Ana Pérez",
                "periodName": "Corte 15 Dic",
                "issueDate": "2026-12-15",
                "dueDate": "2026-12-30",
                "status": "partial",
                "total": "13500.00",
                "paidAmount": "4000.00",
                "remainingAmount": "9500.00",
                "itemsCount": 2
            }],
            "recentPayments": [{
                "id": "pay-1",
                "customerId": "c-1",
                "customerName": "Ana Pérez",
                "invoiceId": null,
                "invoiceNumber": null,
                "invoiceItemId": "p-1",
                "itemDescription": "Bolso negro",
                "amount": "4000.00",
                "method": "sinpe",
                "reference": "123456",
                "notes": "Abono inicial",
                "paidAt": "2026-12-15T12:00:00.000Z"
            }]
        }"#;

        let parsed: Result<DashboardData, _> = serde_json::from_str(json);
        assert!(parsed.is_ok());
        if let Ok(data) = parsed {
            assert_eq!(data.recent_purchases.len(), 1);
            assert_eq!(data.completed_orders.len(), 0);
            assert_eq!(data.recent_invoices.len(), 1);
            assert_eq!(data.recent_payments.len(), 1);
            assert_eq!(data.recent_payments[0].method, "sinpe");
            assert_eq!(
                data.recent_payments[0].item_description.as_deref(),
                Some("Bolso negro")
            );
        }
    }
}
