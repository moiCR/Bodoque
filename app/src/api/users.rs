use serde::{Deserialize, Serialize};

use super::{ApiClient, ApiResponse};
use crate::auth::AuthUser;

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ManagedUser {
    pub id: String,
    pub email: String,
    pub username: String,
    pub name: Option<String>,
    pub lastname: Option<String>,
    pub role: String,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

impl ManagedUser {
    pub fn display_name(&self) -> String {
        let parts: Vec<&str> = [self.name.as_deref(), self.lastname.as_deref()]
            .into_iter()
            .flatten()
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .collect();

        if parts.is_empty() {
            self.username.clone()
        } else {
            parts.join(" ")
        }
    }

    pub fn initials(&self) -> String {
        let name = self.display_name();
        let mut chars = name
            .split_whitespace()
            .filter_map(|word| word.chars().next());
        match (chars.next(), chars.next()) {
            (Some(a), Some(b)) => format!("{}{}", a.to_uppercase(), b.to_uppercase()),
            (Some(_), None) => name.chars().take(2).collect::<String>().to_uppercase(),
            _ => "US".to_string(),
        }
    }

    pub fn to_auth_user(&self) -> AuthUser {
        AuthUser {
            id: self.id.clone(),
            email: self.email.clone(),
            username: self.username.clone(),
            name: self.name.clone(),
            lastname: self.lastname.clone(),
            role: self.role.clone(),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProfilePayload {
    pub email: String,
    pub username: String,
    pub name: Option<String>,
    pub lastname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_password: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_password: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserPayload {
    pub email: String,
    pub username: String,
    pub password: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lastname: Option<String>,
    pub role: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserPayload {
    pub email: String,
    pub username: String,
    pub name: Option<String>,
    pub lastname: Option<String>,
    pub role: String,
    pub is_active: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AuthUserResponse {
    user: AuthUser,
}

#[derive(Debug, Deserialize)]
struct ManagedUserResponse {
    user: ManagedUser,
}

#[derive(Debug, Deserialize)]
struct ManagedUsersListResponse {
    users: Vec<ManagedUser>,
}

#[derive(Debug, Deserialize)]
struct ApiErrorBody {
    error: Option<String>,
    message: Option<String>,
}

fn extract_error(res: &ApiResponse, fallback: &str) -> String {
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

pub async fn update_my_profile(
    api: &ApiClient,
    payload: &UpdateProfilePayload,
) -> Result<AuthUser, String> {
    let res = api
        .patch_json("/auth/me", payload)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(&res, "No se pudo actualizar el perfil"));
    }
    res.json::<AuthUserResponse>()
        .map(|body| body.user)
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

pub async fn list_users(api: &ApiClient) -> Result<Vec<ManagedUser>, String> {
    let res = api
        .get("/auth/users")
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(&res, "No se pudieron cargar los usuarios"));
    }
    res.json::<ManagedUsersListResponse>()
        .map(|body| body.users)
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

pub async fn create_user(
    api: &ApiClient,
    payload: &CreateUserPayload,
) -> Result<ManagedUser, String> {
    let res = api
        .post_json("/auth/users", payload)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(&res, "No se pudo crear el usuario"));
    }
    res.json::<ManagedUserResponse>()
        .map(|body| body.user)
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}

pub async fn update_user(
    api: &ApiClient,
    user_id: &str,
    payload: &UpdateUserPayload,
) -> Result<ManagedUser, String> {
    let path = format!("/auth/users/{user_id}");
    let res = api
        .patch_json(&path, payload)
        .await
        .map_err(|e| format!("Error de conexión: {e}"))?;
    if !res.is_success() {
        return Err(extract_error(&res, "No se pudo actualizar el usuario"));
    }
    res.json::<ManagedUserResponse>()
        .map(|body| body.user)
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))
}
