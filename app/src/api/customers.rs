use serde::{Deserialize, Serialize};

use super::ApiClient;

fn default_zero_money() -> String {
    "0.00".to_string()
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Customer {
    pub id: String,
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub default_shipping: String,
    pub notes: Option<String>,
    pub is_active: bool,
    #[serde(default)]
    pub products_count: i64,
    #[serde(default = "default_zero_money")]
    pub total_paid: String,
    #[serde(default = "default_zero_money")]
    pub total_owed: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveCustomerPayload {
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub default_shipping: String,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ToggleActivePayload {
    is_active: bool,
}

#[derive(Debug, Deserialize)]
struct ListCustomersResponse {
    customers: Vec<Customer>,
}

#[derive(Debug, Deserialize)]
struct CustomerResponse {
    customer: Customer,
}

#[derive(Debug, Deserialize)]
struct ApiErrorBody {
    error: Option<String>,
    message: Option<String>,
}

pub fn encode_query_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        let unreserved = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~');
        if unreserved {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

pub fn build_list_path(query: &str, include_inactive: bool, limit: usize, offset: usize) -> String {
    let mut path = format!("/customers?limit={limit}&offset={offset}");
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

pub fn customer_initials(name: &str) -> String {
    let initials: String = name
        .split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect();
    if initials.is_empty() {
        "?".to_string()
    } else {
        initials
    }
}

pub fn is_positive_amount(amount: &str) -> bool {
    amount
        .trim()
        .parse::<f64>()
        .is_ok_and(|v| v.is_finite() && v > 0.004)
}

pub fn format_colones(amount: &str) -> String {
    let trimmed = amount.trim();
    let Ok(val) = trimmed.parse::<f64>() else {
        return format!("₡{trimmed}");
    };
    if !val.is_finite() {
        return format!("₡{trimmed}");
    }

    let rounded = format!("{val:.2}");
    let (int_part, dec_part) = rounded.split_once('.').unwrap_or((&rounded, "00"));
    let (sign, digits) = if let Some(rest) = int_part.strip_prefix('-') {
        ("-", rest)
    } else {
        ("", int_part)
    };

    let mut formatted_int = String::with_capacity(digits.len() + digits.len() / 3);
    for (idx, ch) in digits.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            formatted_int.push(',');
        }
        formatted_int.push(ch);
    }
    let formatted_int: String = formatted_int.chars().rev().collect();

    if dec_part == "00" {
        format!("{sign}₡{formatted_int}")
    } else {
        format!("{sign}₡{formatted_int}.{dec_part}")
    }
}

pub fn parse_shipping_amount(raw: &str) -> Result<String, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok("1500.00".to_string());
    }
    let cleaned = trimmed
        .trim_start_matches('₡')
        .replace(',', "")
        .trim()
        .to_string();
    let Ok(val) = cleaned.parse::<f64>() else {
        return Err("El envío por defecto debe ser un monto numérico válido");
    };
    if !val.is_finite() || val < 0.0 {
        return Err("El envío por defecto debe ser mayor o igual a 0");
    }
    Ok(format!("{val:.2}"))
}

pub fn parse_optional_coords(
    lat_raw: &str,
    lng_raw: &str,
) -> Result<(Option<f64>, Option<f64>), &'static str> {
    let lat_trimmed = lat_raw.trim();
    let lng_trimmed = lng_raw.trim();

    match (lat_trimmed.is_empty(), lng_trimmed.is_empty()) {
        (true, true) => Ok((None, None)),
        (true, false) | (false, true) => Err("Ingresa latitud y longitud juntas"),
        (false, false) => {
            let lat = lat_trimmed
                .parse::<f64>()
                .map_err(|_| "La latitud debe ser un número válido")?;
            let lng = lng_trimmed
                .parse::<f64>()
                .map_err(|_| "La longitud debe ser un número válido")?;
            if !lat.is_finite() || !(-90.0..=90.0).contains(&lat) {
                return Err("La latitud debe estar entre -90 y 90");
            }
            if !lng.is_finite() || !(-180.0..=180.0).contains(&lng) {
                return Err("La longitud debe estar entre -180 y 180");
            }
            Ok((Some(lat), Some(lng)))
        }
    }
}

fn extract_error_message(res: &super::ApiResponse, fallback: &str) -> String {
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

pub async fn list_customers(
    api: &ApiClient,
    query: &str,
    include_inactive: bool,
) -> Result<Vec<Customer>, String> {
    let page_size = 100usize;
    let mut offset = 0usize;
    let mut all = Vec::new();

    loop {
        let path = build_list_path(query, include_inactive, page_size, offset);
        let res = api
            .get(&path)
            .await
            .map_err(|e| format!("Error de conexión: {e}"))?;
        if !res.is_success() {
            return Err(extract_error_message(
                &res,
                "No se pudieron cargar los clientes",
            ));
        }
        let batch = res
            .json::<ListCustomersResponse>()
            .map(|data| data.customers)
            .map_err(|e| format!("Respuesta inválida del servidor: {e}"))?;
        let count = batch.len();
        all.extend(batch);
        if count < page_size {
            break;
        }
        offset += count;
    }

    Ok(all)
}

pub async fn get_customer(api: &ApiClient, id: &str) -> Result<Customer, String> {
    let path = format!("/customers/{id}");
    let res = api
        .get(&path)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error_message(&res, "No se pudo cargar el cliente"));
    }
    res.json::<CustomerResponse>()
        .map(|data| data.customer)
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

pub async fn create_customer(
    api: &ApiClient,
    payload: &SaveCustomerPayload,
) -> Result<Customer, String> {
    let res = api
        .post_json("/customers", payload)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error_message(&res, "No se pudo crear el cliente"));
    }
    res.json::<CustomerResponse>()
        .map(|data| data.customer)
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

pub async fn update_customer(
    api: &ApiClient,
    id: &str,
    payload: &SaveCustomerPayload,
) -> Result<Customer, String> {
    let path = format!("/customers/{id}");
    let res = api
        .patch_json(&path, payload)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error_message(
            &res,
            "No se pudo actualizar el cliente",
        ));
    }
    res.json::<CustomerResponse>()
        .map(|data| data.customer)
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

pub async fn set_customer_active(
    api: &ApiClient,
    id: &str,
    active: bool,
) -> Result<Customer, String> {
    let path = format!("/customers/{id}");
    let res = if active {
        api.patch_json(&path, &ToggleActivePayload { is_active: true })
            .await
    } else {
        api.delete(&path).await
    }
    .map_err(|e| format!("Error de conexión: {e}"))?;

    if !res.is_success() {
        return Err(extract_error_message(
            &res,
            if active {
                "No se pudo reactivar el cliente"
            } else {
                "No se pudo desactivar el cliente"
            },
        ));
    }

    res.json::<CustomerResponse>()
        .map(|data| data.customer)
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_query_and_build_list_path() {
        assert_eq!(encode_query_component("Juan Pérez"), "Juan%20P%C3%A9rez");
        assert_eq!(
            build_list_path("", false, 50, 0),
            "/customers?limit=50&offset=0"
        );
        assert_eq!(
            build_list_path("  Ana María ", true, 25, 10),
            "/customers?limit=25&offset=10&includeInactive=true&q=Ana%20Mar%C3%ADa"
        );
    }

    #[test]
    fn initials_and_colones_formatting() {
        assert_eq!(customer_initials("Ana María López"), "AM");
        assert_eq!(customer_initials("  carlos  "), "C");
        assert_eq!(customer_initials(""), "?");

        assert_eq!(format_colones("1500.00"), "₡1,500");
        assert_eq!(format_colones("1500.5"), "₡1,500.50");
        assert_eq!(format_colones("0"), "₡0");
        assert_eq!(format_colones("1250000.00"), "₡1,250,000");
    }

    #[test]
    fn shipping_and_coords_validation() {
        assert_eq!(parse_shipping_amount("").unwrap(), "1500.00");
        assert_eq!(parse_shipping_amount("₡2,500").unwrap(), "2500.00");
        assert!(parse_shipping_amount("-10").is_err());
        assert!(parse_shipping_amount("abc").is_err());

        assert_eq!(parse_optional_coords("", "").unwrap(), (None, None));
        assert!(parse_optional_coords("9.93", "").is_err());
        assert!(parse_optional_coords("", "-84.09").is_err());
        assert!(parse_optional_coords("95", "-84.09").is_err());
        assert!(parse_optional_coords("9.93", "-190").is_err());
        assert_eq!(
            parse_optional_coords("9.9281", "-84.0907").unwrap(),
            (Some(9.9281), Some(-84.0907))
        );
    }
}
