use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::ApiClient;
use super::billing::{
    InvoicePayment, PurchaseItem, encode_query_component_proxy, open_named_pdf_for_print,
    save_named_pdf_to_downloads,
};

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GlobalInvoiceBatch {
    pub id: String,
    pub name: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub default_issue_date: Option<String>,
    pub default_due_date: Option<String>,
    #[serde(default)]
    pub pdf_key: Option<String>,
    pub is_closed: bool,
    pub invoices_count: usize,
    pub items_count: i64,
    pub paid_count: usize,
    pub partial_count: usize,
    pub pending_count: usize,
    pub total_amount: String,
    pub paid_amount: String,
    pub remaining_amount: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GlobalInvoice {
    pub id: String,
    pub invoice_number: i32,
    pub customer_id: String,
    pub customer_name: String,
    pub customer_phone: Option<String>,
    pub customer_address: Option<String>,
    pub period_id: Option<String>,
    pub period_name: Option<String>,
    pub period_start: Option<String>,
    pub issue_date: String,
    pub due_date: String,
    pub status: String,
    pub subtotal: String,
    pub shipping_cost: String,
    pub discount: String,
    pub total: String,
    pub paid_amount: String,
    pub remaining_amount: String,
    pub items_count: i64,
    #[serde(default)]
    pub pdf_key: Option<String>,
    pub notes: Option<String>,
    pub items: Vec<PurchaseItem>,
    pub payments: Vec<InvoicePayment>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GlobalInvoicesSummary {
    pub total_batches: usize,
    pub total_invoices: usize,
    pub paid_count: usize,
    pub partial_count: usize,
    pub pending_count: usize,
    pub total_amount: String,
    pub paid_amount: String,
    pub remaining_amount: String,
    pub pending_customers_count: usize,
    pub pending_items_count: i64,
    pub pending_total: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GlobalInvoicesResponse {
    pub batches: Vec<GlobalInvoiceBatch>,
    pub invoices: Vec<GlobalInvoice>,
    pub summary: GlobalInvoicesSummary,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GlobalPreviewCustomer {
    pub customer_id: String,
    pub customer_name: String,
    pub customer_address: Option<String>,
    pub last_invoice_issue_date: Option<String>,
    pub period_start: String,
    pub items_count: i64,
    pub purchases_count: usize,
    pub subtotal: String,
    pub shipping_cost: String,
    pub total: String,
    pub prepaid_amount: String,
    pub remaining_amount: String,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GlobalPreviewSummary {
    pub customers_count: usize,
    pub items_count: i64,
    pub total: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GlobalPreviewResponse {
    pub issue_date: String,
    pub due_date: String,
    pub suggested_name: String,
    pub customers: Vec<GlobalPreviewCustomer>,
    pub summary: GlobalPreviewSummary,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateGlobalBatchPayload {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub issue_date: String,
    pub due_date: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub customer_ids: Vec<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateGlobalBatchResponse {
    pub batch: GlobalInvoiceBatch,
    pub invoices: Vec<GlobalInvoice>,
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

pub async fn fetch_global_invoices(api: &ApiClient) -> Result<GlobalInvoicesResponse, String> {
    let res = api
        .get("/invoices/global")
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(&res, "No se pudieron cargar las facturas"));
    }
    res.json::<GlobalInvoicesResponse>()
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

pub async fn preview_global_invoices(
    api: &ApiClient,
    issue_date: &str,
) -> Result<GlobalPreviewResponse, String> {
    let path = if issue_date.trim().is_empty() {
        "/invoices/global/preview".to_string()
    } else {
        format!(
            "/invoices/global/preview?issueDate={}",
            encode_query_component_proxy(issue_date.trim())
        )
    };
    let res = api
        .get(&path)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(&res, "No se pudo cargar la vista previa"));
    }
    res.json::<GlobalPreviewResponse>()
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

pub async fn generate_global_batch(
    api: &ApiClient,
    payload: &GenerateGlobalBatchPayload,
) -> Result<GenerateGlobalBatchResponse, String> {
    let res = api
        .post_json("/invoices/global/generate", payload)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(&res, "No se pudo generar el corte global"));
    }
    res.json::<GenerateGlobalBatchResponse>()
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

pub async fn download_batch_pdf(api: &ApiClient, batch_id: &str) -> Result<Vec<u8>, String> {
    let path = format!("/invoices/batches/{batch_id}/pdf");
    let res = api
        .get(&path)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(&res, "No se pudo descargar el PDF del lote"));
    }
    Ok(res.bytes().to_vec())
}

fn sanitize_batch_filename(batch_name: &str) -> String {
    let clean: String = batch_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = clean.trim_matches('-');
    if trimmed.is_empty() {
        "Facturas-Lote.pdf".to_string()
    } else {
        format!("Facturas-{trimmed}.pdf")
    }
}

pub fn save_batch_pdf_to_downloads(batch_name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    save_named_pdf_to_downloads(&sanitize_batch_filename(batch_name), bytes)
}

pub fn open_batch_pdf_for_print(batch_name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    open_named_pdf_for_print(&sanitize_batch_filename(batch_name), bytes)
}
