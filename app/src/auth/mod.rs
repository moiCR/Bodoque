use gpui::{App, Global};
use serde::{Deserialize, Serialize};

use crate::api::ApiExt;

pub const CREDENTIAL_KEY: &str = "bodoque://session";

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct AuthUser {
    pub id: String,
    pub email: String,
    pub username: String,
    pub name: Option<String>,
    pub lastname: Option<String>,
    pub role: String,
}

impl AuthUser {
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
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoredSession {
    pub token: String,
    pub user: AuthUser,
}

pub fn encode_stored_session(session: &StoredSession) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(session)
}

pub fn decode_stored_session(bytes: &[u8]) -> Option<StoredSession> {
    let session = serde_json::from_slice::<StoredSession>(bytes).ok()?;
    if session.token.trim().is_empty() {
        return None;
    }
    Some(session)
}

#[derive(Default, Clone)]
pub struct AuthSession {
    pub user: Option<AuthUser>,
    pub token: Option<String>,
}

impl Global for AuthSession {}

pub fn init(cx: &mut App) {
    cx.set_global(AuthSession::default());
}

fn persist_session(cx: &App, token: String, user: AuthUser) {
    let username = user.username.clone();
    let payload = StoredSession { token, user };
    if let Ok(bytes) = encode_stored_session(&payload) {
        cx.write_credentials(CREDENTIAL_KEY, &username, &bytes)
            .detach();
    }
}

pub trait AuthExt {
    fn auth_user(&self) -> Option<AuthUser>;
    fn is_authenticated(&self) -> bool;
    fn restore_session(&mut self, token: String, user: AuthUser);
    fn refresh_user(&mut self, user: AuthUser);
    fn set_session(&mut self, token: String, user: AuthUser);
    fn logout(&mut self);
}

impl AuthExt for App {
    fn auth_user(&self) -> Option<AuthUser> {
        self.try_global::<AuthSession>()
            .and_then(|session| session.user.clone())
    }

    fn is_authenticated(&self) -> bool {
        self.try_global::<AuthSession>()
            .map(|session| session.user.is_some() && session.token.is_some())
            .unwrap_or(false)
    }

    fn restore_session(&mut self, token: String, user: AuthUser) {
        self.api().set_token(token.clone());
        self.set_global(AuthSession {
            user: Some(user),
            token: Some(token),
        });
    }

    fn refresh_user(&mut self, user: AuthUser) {
        let existing_token = self
            .try_global::<AuthSession>()
            .and_then(|session| session.token.clone());
        if let Some(token) = existing_token {
            persist_session(self, token.clone(), user.clone());
            self.set_global(AuthSession {
                user: Some(user),
                token: Some(token),
            });
        }
    }

    fn set_session(&mut self, token: String, user: AuthUser) {
        self.api().set_token(token.clone());
        persist_session(self, token.clone(), user.clone());
        self.set_global(AuthSession {
            user: Some(user),
            token: Some(token),
        });
    }

    fn logout(&mut self) {
        self.api().clear_token();
        self.set_global(AuthSession::default());
        self.delete_credentials(CREDENTIAL_KEY).detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_session_round_trips_and_rejects_empty_token() {
        let session = StoredSession {
            token: "jwt.token.value".into(),
            user: AuthUser {
                id: "u-1".into(),
                email: "admin@bodoque.local".into(),
                username: "admin".into(),
                name: Some("Admin".into()),
                lastname: None,
                role: "admin".into(),
            },
        };

        let encoded = encode_stored_session(&session).unwrap();
        let decoded = decode_stored_session(&encoded).unwrap();
        assert_eq!(decoded, session);

        let empty_token = StoredSession {
            token: "   ".into(),
            user: session.user,
        };
        let encoded_empty = encode_stored_session(&empty_token).unwrap();
        assert!(decode_stored_session(&encoded_empty).is_none());
        assert!(decode_stored_session(b"not-json").is_none());
    }
}
