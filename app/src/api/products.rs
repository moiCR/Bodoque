use serde::Deserialize;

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

#[derive(Debug, Deserialize)]
struct ListProductsResponse {
    products: Vec<Product>,
}

pub async fn list_products(api: &ApiClient, query: &str) -> Result<Vec<Product>, String> {
    let trimmed = query.trim();
    let path = if trimmed.is_empty() {
        "/products?limit=50&offset=0".to_string()
    } else {
        format!(
            "/products?limit=50&offset=0&q={}",
            encode_query_component(trimmed)
        )
    };

    let res = api
        .get(&path)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(format!(
            "No se pudieron cargar los productos (HTTP {})",
            res.status().as_u16()
        ));
    }
    res.json::<ListProductsResponse>()
        .map(|data| data.products)
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}
