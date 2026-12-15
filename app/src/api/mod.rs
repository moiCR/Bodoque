pub mod customers;

use std::fmt;
use std::sync::{Arc, OnceLock, RwLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui::{App, Global};
use hmac::{Hmac, Mac};
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue};
use reqwest::{Client, Method, Request, RequestBuilder, StatusCode};
use serde::Serialize;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};
use uuid::Uuid;

include!(concat!(env!("OUT_DIR"), "/app_secret.rs"));

type HmacSha256 = Hmac<Sha256>;

const TIMESTAMP_HEADER: &str = "x-timestamp";
const NONCE_HEADER: &str = "x-nonce";
const SIGNATURE_HEADER: &str = "x-signature";

static TOKIO_RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
static DEFAULT_CLIENT: OnceLock<ApiClient> = OnceLock::new();

fn tokio_runtime() -> &'static tokio::runtime::Runtime {
    TOKIO_RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("failed to start tokio runtime for ApiClient")
    })
}

/// Returns the shared process-wide `ApiClient` instance (reuses connection pool).
pub fn client() -> &'static ApiClient {
    DEFAULT_CLIENT.get_or_init(ApiClient::new)
}

/// Registers the default `ApiClient` as a GPUI global so `cx.api()` works everywhere.
pub fn init(cx: &mut App) {
    cx.set_global(client().clone());
}

/// Registers a custom `ApiClient` (e.g. custom base URL) as a GPUI global.
pub fn init_with(cx: &mut App, api_client: ApiClient) {
    cx.set_global(api_client);
}

/// GPUI extension trait so any `App` or `Context<T>` can call `cx.api()`.
/// Returns an owned lightweight `ApiClient` handle (Arc-backed) so it can be
/// moved straight into `cx.spawn(...)` without `.clone()` or borrow conflicts.
pub trait ApiExt {
    fn api(&self) -> ApiClient;
}

impl ApiExt for App {
    fn api(&self) -> ApiClient {
        self.try_global::<ApiClient>()
            .cloned()
            .unwrap_or_else(|| client().clone())
    }
}

#[derive(Debug)]
pub enum ApiError {
    Reqwest(reqwest::Error),
    Json(serde_json::Error),
    Utf8(std::string::FromUtf8Error),
    StreamingBodyNotSupported,
    ClockError,
    InvalidHeader,
    RuntimeJoin,
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Reqwest(err) => write!(f, "HTTP request error: {err}"),
            Self::Json(err) => write!(f, "JSON error: {err}"),
            Self::Utf8(err) => write!(f, "UTF-8 decode error: {err}"),
            Self::StreamingBodyNotSupported => {
                write!(f, "streaming request bodies cannot be HMAC-signed")
            }
            Self::ClockError => write!(f, "system clock is before UNIX epoch"),
            Self::InvalidHeader => write!(f, "failed to construct signature header"),
            Self::RuntimeJoin => write!(f, "background HTTP task panicked or was cancelled"),
        }
    }
}

impl std::error::Error for ApiError {}

impl From<reqwest::Error> for ApiError {
    fn from(err: reqwest::Error) -> Self {
        Self::Reqwest(err)
    }
}

impl From<serde_json::Error> for ApiError {
    fn from(err: serde_json::Error) -> Self {
        Self::Json(err)
    }
}

impl From<std::string::FromUtf8Error> for ApiError {
    fn from(err: std::string::FromUtf8Error) -> Self {
        Self::Utf8(err)
    }
}

/// Buffered HTTP response safe to inspect from GPUI's executor without needing Tokio.
#[derive(Debug, Clone)]
pub struct ApiResponse {
    status: StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
}

impl ApiResponse {
    pub fn status(&self) -> StatusCode {
        self.status
    }

    pub fn is_success(&self) -> bool {
        self.status.is_success()
    }

    pub fn headers(&self) -> &HeaderMap {
        &self.headers
    }

    pub fn bytes(&self) -> &[u8] {
        &self.body
    }

    pub fn text(&self) -> Result<String, ApiError> {
        Ok(String::from_utf8(self.body.clone())?)
    }

    pub fn json<T: DeserializeOwned>(&self) -> Result<T, ApiError> {
        Ok(serde_json::from_slice(&self.body)?)
    }
}

#[derive(Clone)]
pub struct ApiClient {
    client: Client,
    base_url: Arc<str>,
    auth_token: Arc<RwLock<Option<String>>>,
}

impl Global for ApiClient {}

impl Default for ApiClient {
    fn default() -> Self {
        Self::new()
    }
}

impl ApiClient {
    pub fn new() -> Self {
        Self::with_base_url(DEFAULT_API_BASE_URL)
    }

    pub fn with_base_url(base_url: impl Into<String>) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("failed to build reqwest client");
        let base_url: Arc<str> = Arc::from(base_url.into().trim_end_matches('/'));
        Self {
            client,
            base_url,
            auth_token: Arc::new(RwLock::new(None)),
        }
    }

    pub fn set_token(&self, token: impl Into<String>) {
        if let Ok(mut guard) = self.auth_token.write() {
            *guard = Some(token.into());
        }
    }

    pub fn clear_token(&self) {
        if let Ok(mut guard) = self.auth_token.write() {
            *guard = None;
        }
    }

    pub fn has_token(&self) -> bool {
        self.auth_token
            .read()
            .map(|guard| guard.is_some())
            .unwrap_or(false)
    }

    pub fn token(&self) -> Option<String> {
        self.auth_token
            .read()
            .ok()
            .and_then(|guard| guard.clone())
    }

    fn attach_bearer_token(&self, req: &mut Request) -> Result<(), ApiError> {
        if req.headers().contains_key(AUTHORIZATION) {
            return Ok(());
        }
        if let Some(token) = self.token() {
            let value = HeaderValue::from_str(&format!("Bearer {token}"))
                .map_err(|_| ApiError::InvalidHeader)?;
            req.headers_mut().insert(AUTHORIZATION, value);
        }
        Ok(())
    }

    pub fn build_url(&self, path: &str) -> String {
        if path.starts_with("http://") || path.starts_with("https://") {
            return path.to_string();
        }
        let normalized = if path.starts_with('/') {
            path.to_string()
        } else {
            format!("/{path}")
        };
        format!("{}{}", self.base_url, normalized)
    }

    pub fn request(&self, method: Method, path: &str) -> RequestBuilder {
        self.client.request(method, self.build_url(path))
    }

    /// Signs and executes the request on the background Tokio runtime so it can
    /// be `.await`ed directly from GPUI's `cx.spawn(...)` tasks.
    pub async fn send(&self, mut req: Request) -> Result<ApiResponse, ApiError> {
        self.attach_bearer_token(&mut req)?;
        sign_request(&mut req)?;
        let client = self.client.clone();
        let handle = tokio_runtime().handle().clone();

        handle
            .spawn(async move {
                let res = client.execute(req).await?;
                let status = res.status();
                let headers = res.headers().clone();
                let body = res.bytes().await?.to_vec();
                Ok::<ApiResponse, ApiError>(ApiResponse {
                    status,
                    headers,
                    body,
                })
            })
            .await
            .map_err(|_| ApiError::RuntimeJoin)?
    }

    pub async fn get(&self, path: &str) -> Result<ApiResponse, ApiError> {
        let req = self.request(Method::GET, path).build()?;
        self.send(req).await
    }

    pub async fn delete(&self, path: &str) -> Result<ApiResponse, ApiError> {
        let req = self.request(Method::DELETE, path).build()?;
        self.send(req).await
    }

    pub async fn post_json<T: Serialize + ?Sized>(
        &self,
        path: &str,
        body: &T,
    ) -> Result<ApiResponse, ApiError> {
        self.send_json(Method::POST, path, body).await
    }

    pub async fn put_json<T: Serialize + ?Sized>(
        &self,
        path: &str,
        body: &T,
    ) -> Result<ApiResponse, ApiError> {
        self.send_json(Method::PUT, path, body).await
    }

    pub async fn patch_json<T: Serialize + ?Sized>(
        &self,
        path: &str,
        body: &T,
    ) -> Result<ApiResponse, ApiError> {
        self.send_json(Method::PATCH, path, body).await
    }

    async fn send_json<T: Serialize + ?Sized>(
        &self,
        method: Method,
        path: &str,
        body: &T,
    ) -> Result<ApiResponse, ApiError> {
        let bytes = serde_json::to_vec(body)?;
        let req = self
            .request(method, path)
            .header(CONTENT_TYPE, "application/json")
            .body(bytes)
            .build()?;
        self.send(req).await
    }
}

pub fn sign_request(req: &mut Request) -> Result<(), ApiError> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| ApiError::ClockError)?
        .as_secs()
        .to_string();
    let nonce = Uuid::new_v4().to_string();

    let body_bytes: &[u8] = match req.body() {
        None => &[],
        Some(body) => body
            .as_bytes()
            .ok_or(ApiError::StreamingBodyNotSupported)?,
    };

    let url = req.url();
    let path_and_query = match url.query() {
        Some(q) if !q.is_empty() => format!("{}?{}", url.path(), q),
        _ => url.path().to_string(),
    };

    let secret = reveal_app_secret();
    let signature = compute_signature(
        secret.as_slice(),
        req.method().as_str(),
        &path_and_query,
        &timestamp,
        &nonce,
        body_bytes,
    );

    let headers = req.headers_mut();
    headers.insert(
        HeaderName::from_static(TIMESTAMP_HEADER),
        HeaderValue::from_str(&timestamp).map_err(|_| ApiError::InvalidHeader)?,
    );
    headers.insert(
        HeaderName::from_static(NONCE_HEADER),
        HeaderValue::from_str(&nonce).map_err(|_| ApiError::InvalidHeader)?,
    );
    headers.insert(
        HeaderName::from_static(SIGNATURE_HEADER),
        HeaderValue::from_str(&signature).map_err(|_| ApiError::InvalidHeader)?,
    );

    Ok(())
}

pub fn compute_signature(
    secret: &[u8],
    method: &str,
    path_and_query: &str,
    timestamp: &str,
    nonce: &str,
    body: &[u8],
) -> String {
    let body_hash = hex::encode(Sha256::digest(body));
    let canonical = format!(
        "{}\n{}\n{}\n{}\n{}",
        method.to_ascii_uppercase(),
        path_and_query,
        timestamp,
        nonce,
        body_hash
    );

    let mut mac = HmacSha256::new_from_slice(secret).expect("HMAC accepts keys of any size");
    mac.update(canonical.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obfuscated_secret_round_trips() {
        let secret = reveal_app_secret();
        assert!(!secret.is_empty());
    }

    #[test]
    fn canonical_signature_matches_known_vector() {
        // Cross-checked byte-for-byte against backend Web Crypto HMAC-SHA256 test.
        let expected = "ffafa5de60ed134a2a04d53ae9bb9d0427b115d9bc9a4de1efd5b435cf9d11e1";
        let sig = compute_signature(
            b"test-secret-key-at-least-32-bytes-long",
            "POST",
            "/contracts?status=active",
            "1765683600",
            "550e8400-e29b-41d4-a716-446655440000",
            br#"{"hello":"world"}"#,
        );
        assert_eq!(sig, expected);
        assert_eq!(
            sig,
            compute_signature(
                b"test-secret-key-at-least-32-bytes-long",
                "post",
                "/contracts?status=active",
                "1765683600",
                "550e8400-e29b-41d4-a716-446655440000",
                br#"{"hello":"world"}"#,
            )
        );
    }

    #[test]
    fn sign_request_attaches_headers() {
        let client = Client::new();
        let mut req = client
            .post("http://localhost:3000/test?foo=bar")
            .body(r#"{"a":1}"#)
            .build()
            .unwrap();
        sign_request(&mut req).unwrap();

        assert!(req.headers().contains_key(TIMESTAMP_HEADER));
        assert!(req.headers().contains_key(NONCE_HEADER));
        let sig = req
            .headers()
            .get(SIGNATURE_HEADER)
            .unwrap()
            .to_str()
            .unwrap();
        assert_eq!(sig.len(), 64);
    }

    #[test]
    fn token_lifecycle_attaches_and_clears_bearer_header() {
        let api = ApiClient::with_base_url("http://localhost:3000");
        assert!(!api.has_token());
        assert!(api.token().is_none());

        api.set_token("jwt-token-123");
        assert!(api.has_token());
        assert_eq!(api.token().as_deref(), Some("jwt-token-123"));

        let mut req = api.request(Method::GET, "/auth/me").build().unwrap();
        api.attach_bearer_token(&mut req).unwrap();
        assert_eq!(
            req.headers().get(AUTHORIZATION).unwrap().to_str().unwrap(),
            "Bearer jwt-token-123"
        );

        api.clear_token();
        assert!(!api.has_token());
        assert!(api.token().is_none());

        let mut req2 = api.request(Method::GET, "/auth/me").build().unwrap();
        api.attach_bearer_token(&mut req2).unwrap();
        assert!(!req2.headers().contains_key(AUTHORIZATION));
    }

    #[allow(dead_code)]
    fn assert_api_ext_works_on_app_and_context<T: 'static>(
        app: &App,
        cx: &mut gpui::Context<T>,
    ) {
        let _a: ApiClient = app.api();
        let _b: ApiClient = cx.api();
    }
}
