use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::ApiClient;

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseItem {
    pub id: String,
    pub customer_id: String,
    pub invoice_id: Option<String>,
    pub invoice_number: Option<i32>,
    pub invoice_status: Option<String>,
    pub product_id: Option<String>,
    pub purchased_at: String,
    pub position: i32,
    pub quantity: i32,
    pub description: String,
    pub product_code: Option<String>,
    pub variant_label: Option<String>,
    pub note: Option<String>,
    pub unit_price: String,
    pub line_total: String,
    #[serde(default)]
    pub is_delivered: bool,
    #[serde(default)]
    pub delivered_at: Option<String>,
    #[serde(default = "default_zero_money")]
    pub paid_amount: String,
    #[serde(default = "default_zero_money")]
    pub remaining_amount: String,
    #[serde(default = "default_pending_status")]
    pub payment_status: String,
}

fn default_zero_money() -> String {
    "0.00".to_string()
}

fn default_pending_status() -> String {
    "pending".to_string()
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseSummary {
    pub total_count: i64,
    pub uninvoiced_count: i64,
    pub uninvoiced_total: String,
}

#[derive(Debug, Deserialize)]
pub struct PurchasesResponse {
    pub purchases: Vec<PurchaseItem>,
    pub summary: PurchaseSummary,
}

#[derive(Debug, Deserialize)]
struct PurchaseResponse {
    purchase: PurchaseItem,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePurchasePayload {
    pub product_id: Option<String>,
    pub description: String,
    pub product_code: Option<String>,
    pub variant_label: Option<String>,
    pub note: Option<String>,
    pub quantity: i32,
    pub unit_price: String,
    pub purchased_at: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct InvoicePayment {
    pub id: String,
    pub invoice_id: String,
    pub amount: String,
    pub method: String,
    pub reference: Option<String>,
    pub paid_at: String,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CustomerInvoice {
    pub id: String,
    pub invoice_number: i32,
    pub customer_id: String,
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
pub struct InvoicesSummary {
    pub total_invoices: usize,
    pub paid_count: usize,
    pub partial_count: usize,
    pub pending_count: usize,
    pub uninvoiced_count: i64,
    pub uninvoiced_total: String,
    pub last_invoice_issue_date: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CustomerInvoicesResponse {
    pub invoices: Vec<CustomerInvoice>,
    pub summary: InvoicesSummary,
}

#[derive(Debug, Deserialize)]
struct CustomerInvoiceResponse {
    invoice: CustomerInvoice,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateInvoicePayload {
    pub issue_date: String,
    pub due_date: String,
    pub shipping_cost: String,
    pub discount: String,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordPaymentPayload {
    pub amount: String,
    pub method: String,
    pub reference: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePurchaseDeliveryPayload {
    pub is_delivered: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PayPurchasePayload {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mark_full: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    pub method: String,
    pub reference: Option<String>,
    pub notes: Option<String>,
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

pub(crate) fn encode_query_component_proxy(input: &str) -> String {
    super::customers::encode_query_component(input)
}

pub fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    (year as i32, m as u32, d as u32)
}

pub fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = year - if month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m_adj = month + if month > 2 { -3 } else { 9 };
    let doy = (153 * m_adj + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn today_iso_date() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn add_days_iso(iso: &str, offset_days: i64) -> String {
    let mut parts = iso.trim().split('-');
    let Some(y) = parts.next().and_then(|s| s.parse::<i64>().ok()) else {
        return iso.to_string();
    };
    let Some(m) = parts.next().and_then(|s| s.parse::<i64>().ok()) else {
        return iso.to_string();
    };
    let Some(d) = parts.next().and_then(|s| s.parse::<i64>().ok()) else {
        return iso.to_string();
    };
    let total_days = days_from_civil(y, m, d) + offset_days;
    let (ny, nm, nd) = civil_from_days(total_days);
    format!("{ny:04}-{nm:02}-{nd:02}")
}

pub fn parse_positive_money(raw: &str, field_name: &str) -> Result<String, String> {
    let cleaned = raw
        .trim()
        .trim_start_matches('₡')
        .replace(',', "")
        .trim()
        .to_string();
    let Ok(val) = cleaned.parse::<f64>() else {
        return Err(format!("{field_name} debe ser un monto válido"));
    };
    if !val.is_finite() || val < 0.0 {
        return Err(format!("{field_name} debe ser mayor o igual a 0"));
    }
    Ok(format!("{val:.2}"))
}

pub async fn list_customer_purchases(
    api: &ApiClient,
    customer_id: &str,
) -> Result<PurchasesResponse, String> {
    let path = format!("/customers/{customer_id}/purchases");
    let res = api
        .get(&path)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(&res, "No se pudieron cargar las compras"));
    }
    res.json::<PurchasesResponse>()
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

pub async fn create_customer_purchase(
    api: &ApiClient,
    customer_id: &str,
    payload: &CreatePurchasePayload,
) -> Result<PurchaseItem, String> {
    let path = format!("/customers/{customer_id}/purchases");
    let res = api
        .post_json(&path, payload)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(&res, "No se pudo registrar la compra"));
    }
    res.json::<PurchaseResponse>()
        .map(|d| d.purchase)
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

pub async fn delete_customer_purchase(
    api: &ApiClient,
    customer_id: &str,
    purchase_id: &str,
) -> Result<(), String> {
    let path = format!("/customers/{customer_id}/purchases/{purchase_id}");
    let res = api
        .delete(&path)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(&res, "No se pudo eliminar la compra"));
    }
    Ok(())
}

pub async fn toggle_purchase_delivered(
    api: &ApiClient,
    customer_id: &str,
    purchase_id: &str,
    is_delivered: bool,
) -> Result<PurchaseItem, String> {
    let path = format!("/customers/{customer_id}/purchases/{purchase_id}");
    let payload = UpdatePurchaseDeliveryPayload { is_delivered };
    let res = api
        .patch_json(&path, &payload)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(&res, "No se pudo actualizar la entrega"));
    }
    res.json::<PurchaseResponse>()
        .map(|d| d.purchase)
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

pub async fn pay_customer_purchase(
    api: &ApiClient,
    customer_id: &str,
    purchase_id: &str,
    payload: &PayPurchasePayload,
) -> Result<PurchaseItem, String> {
    let path = format!("/customers/{customer_id}/purchases/{purchase_id}/pay");
    let res = api
        .post_json(&path, payload)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(&res, "No se pudo registrar el pago"));
    }
    res.json::<PurchaseResponse>()
        .map(|d| d.purchase)
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

pub async fn list_customer_invoices(
    api: &ApiClient,
    customer_id: &str,
) -> Result<CustomerInvoicesResponse, String> {
    let path = format!("/customers/{customer_id}/invoices");
    let res = api
        .get(&path)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(&res, "No se pudieron cargar las facturas"));
    }
    res.json::<CustomerInvoicesResponse>()
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

pub async fn generate_customer_invoice(
    api: &ApiClient,
    customer_id: &str,
    payload: &GenerateInvoicePayload,
) -> Result<CustomerInvoice, String> {
    let path = format!("/customers/{customer_id}/invoices/generate");
    let res = api
        .post_json(&path, payload)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(&res, "No se pudo generar la factura"));
    }
    res.json::<CustomerInvoiceResponse>()
        .map(|d| d.invoice)
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

pub async fn record_invoice_payment(
    api: &ApiClient,
    customer_id: &str,
    invoice_id: &str,
    payload: &RecordPaymentPayload,
) -> Result<CustomerInvoice, String> {
    let path = format!("/customers/{customer_id}/invoices/{invoice_id}/payments");
    let res = api
        .post_json(&path, payload)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(&res, "No se pudo registrar el abono"));
    }
    res.json::<CustomerInvoiceResponse>()
        .map(|d| d.invoice)
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

pub async fn download_invoice_pdf(
    api: &ApiClient,
    customer_id: &str,
    invoice_id: &str,
) -> Result<Vec<u8>, String> {
    let path = format!("/customers/{customer_id}/invoices/{invoice_id}/pdf");
    let res = api
        .get(&path)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(&res, "No se pudo generar el PDF"));
    }
    Ok(res.bytes().to_vec())
}

fn downloads_dir() -> PathBuf {
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let candidate = PathBuf::from(profile).join("Downloads");
        if candidate.exists() {
            return candidate;
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let candidate = PathBuf::from(home).join("Downloads");
        if candidate.exists() {
            return candidate;
        }
    }
    std::env::temp_dir()
}

pub fn save_named_pdf_to_downloads(file_name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let path = downloads_dir().join(file_name);
    std::fs::write(&path, bytes).map_err(|e| format!("No se pudo guardar el PDF: {e}"))?;
    Ok(path)
}

pub fn open_named_pdf_for_print(file_name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let path = std::env::temp_dir().join(file_name);
    std::fs::write(&path, bytes).map_err(|e| format!("No se pudo preparar el PDF: {e}"))?;

    #[cfg(target_os = "windows")]
    let spawn_res = Command::new("cmd")
        .args(["/C", "start", "", &path.to_string_lossy()])
        .spawn();
    #[cfg(target_os = "macos")]
    let spawn_res = Command::new("open").arg(&path).spawn();
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    let spawn_res = Command::new("xdg-open").arg(&path).spawn();

    spawn_res.map_err(|e| format!("No se pudo abrir el PDF: {e}"))?;
    Ok(path)
}

pub fn save_pdf_to_downloads(invoice_number: i32, bytes: &[u8]) -> Result<PathBuf, String> {
    save_named_pdf_to_downloads(&format!("Factura-Bodoque-{invoice_number}.pdf"), bytes)
}

pub fn open_pdf_for_print(invoice_number: i32, bytes: &[u8]) -> Result<PathBuf, String> {
    open_named_pdf_for_print(&format!("Factura-Bodoque-{invoice_number}.pdf"), bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_round_trip_and_addition() {
        assert_eq!(
            civil_from_days(days_from_civil(2026, 12, 14)),
            (2026, 12, 14)
        );
        assert_eq!(add_days_iso("2026-12-14", 7), "2026-12-21");
        assert_eq!(add_days_iso("2026-12-28", 7), "2027-01-04");
        assert_eq!(today_iso_date().len(), 10);
    }

    #[test]
    fn parses_positive_money_safely() {
        assert_eq!(
            parse_positive_money("₡2,500.5", "Precio").unwrap(),
            "2500.50"
        );
        assert!(parse_positive_money("-1", "Precio").is_err());
        assert!(parse_positive_money("abc", "Precio").is_err());
    }
}
