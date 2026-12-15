use serde::{Deserialize, Serialize};

use super::ApiClient;
use super::customers::encode_query_component;

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Product {
    pub id: String,
    pub code: Option<String>,
    pub name: String,
    pub color: Option<String>,
    pub size: Option<String>,
    pub design_ref: Option<String>,
    pub default_price: String,
    pub is_active: bool,
}

impl Product {
    pub fn variant_summary(&self) -> Option<String> {
        let parts: Vec<&str> = [
            self.color.as_deref(),
            self.size.as_deref(),
            self.design_ref.as_deref(),
        ]
        .into_iter()
        .flatten()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();

        if parts.is_empty() {
            None
        } else {
            Some(parts.join(" · "))
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveProductPayload {
    pub code: Option<String>,
    pub name: String,
    pub color: Option<String>,
    pub size: Option<String>,
    pub design_ref: Option<String>,
    pub default_price: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SetProductActivePayload {
    is_active: bool,
}

#[derive(Debug, Deserialize)]
struct ListProductsResponse {
    products: Vec<Product>,
}

#[derive(Debug, Deserialize)]
struct ProductResponse {
    product: Product,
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

pub fn parse_product_price(raw: &str) -> Result<String, &'static str> {
    let cleaned = raw
        .trim()
        .trim_start_matches('₡')
        .replace(',', "")
        .trim()
        .to_string();
    if cleaned.is_empty() {
        return Err("El precio del producto es obligatorio");
    }
    let Ok(val) = cleaned.parse::<f64>() else {
        return Err("El precio debe ser un monto numérico válido");
    };
    if !val.is_finite() || val < 0.0 {
        return Err("El precio debe ser mayor o igual a 0");
    }
    Ok(format!("{val:.2}"))
}

pub fn build_list_path(query: &str, include_inactive: bool, limit: usize) -> String {
    build_list_path_with_offset(query, include_inactive, limit, 0)
}

fn build_list_path_with_offset(
    query: &str,
    include_inactive: bool,
    limit: usize,
    offset: usize,
) -> String {
    let clamped_limit = limit.clamp(1, 100);
    let mut path = format!("/products?limit={clamped_limit}&offset={offset}");
    if include_inactive {
        path.push_str("&includeInactive=true");
    }
    let trimmed = query.trim();
    if !trimmed.is_empty() {
        path.push_str("&q=");
        path.push_str(&encode_query_component(trimmed));
    }
    path
}

pub async fn list_products_with_options(
    api: &ApiClient,
    query: &str,
    include_inactive: bool,
    limit: usize,
) -> Result<Vec<Product>, String> {
    let page_limit = limit.clamp(1, 100);
    let mut all = Vec::new();
    let mut offset = 0usize;

    loop {
        let path = build_list_path_with_offset(query, include_inactive, page_limit, offset);
        let res = api
            .get(&path)
            .await
            .map_err(|e| format!("Error de conexión: {e}"))?;
        if !res.is_success() {
            return Err(extract_error(&res, "No se pudieron cargar los productos"));
        }
        let batch = res
            .json::<ListProductsResponse>()
            .map(|data| data.products)
            .map_err(|e| format!("Respuesta inválida del servidor: {e}"))?;
        let fetched = batch.len();
        all.extend(batch);

        if fetched < page_limit || !query.trim().is_empty() {
            break;
        }
        offset = offset.saturating_add(page_limit);
    }

    Ok(all)
}

pub async fn list_products(api: &ApiClient, query: &str) -> Result<Vec<Product>, String> {
    list_products_with_options(api, query, false, 100).await
}

pub async fn create_product(
    api: &ApiClient,
    payload: &SaveProductPayload,
) -> Result<Product, String> {
    let res = api
        .post_json("/products", payload)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(&res, "No se pudo crear el producto"));
    }
    res.json::<ProductResponse>()
        .map(|data| data.product)
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

pub async fn update_product(
    api: &ApiClient,
    id: &str,
    payload: &SaveProductPayload,
) -> Result<Product, String> {
    let path = format!("/products/{id}");
    let res = api
        .patch_json(&path, payload)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(&res, "No se pudo actualizar el producto"));
    }
    res.json::<ProductResponse>()
        .map(|data| data.product)
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

pub async fn set_product_active(
    api: &ApiClient,
    id: &str,
    is_active: bool,
) -> Result<Product, String> {
    let path = format!("/products/{id}");
    let payload = SetProductActivePayload { is_active };
    let res = api
        .patch_json(&path, &payload)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(
            &res,
            "No se pudo cambiar el estado del producto",
        ));
    }
    res.json::<ProductResponse>()
        .map(|data| data.product)
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_product_price_cleanly() {
        assert_eq!(parse_product_price("5500").unwrap(), "5500.00");
        assert_eq!(parse_product_price("₡ 12,350.5").unwrap(), "12350.50");
        assert_eq!(parse_product_price("0").unwrap(), "0.00");
        assert!(parse_product_price("").is_err());
        assert!(parse_product_price("-10").is_err());
        assert!(parse_product_price("abc").is_err());
    }

    #[test]
    fn build_list_path_encodes_and_clamps_limit() {
        assert_eq!(
            build_list_path("", false, 200),
            "/products?limit=100&offset=0"
        );
        assert_eq!(
            build_list_path("camisa azul", true, 50),
            "/products?limit=50&offset=0&includeInactive=true&q=camisa%20azul"
        );
    }

    #[test]
    fn variant_summary_joins_non_empty_parts() {
        let p = Product {
            id: "p1".to_string(),
            code: Some("CAM-01".to_string()),
            name: "Camisa".to_string(),
            color: Some("Negro".to_string()),
            size: Some("M".to_string()),
            design_ref: Some("V2".to_string()),
            default_price: "8500.00".to_string(),
            is_active: true,
        };
        assert_eq!(p.variant_summary().as_deref(), Some("Negro · M · V2"));

        let p_empty = Product {
            color: None,
            size: Some("  ".to_string()),
            design_ref: None,
            ..p
        };
        assert_eq!(p_empty.variant_summary(), None);
    }
}
