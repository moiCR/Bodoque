use gpui::{App, Global};
use serde::Deserialize;

use crate::api::ApiExt;

#[derive(Debug, Clone, Deserialize)]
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

#[derive(Default, Clone)]
pub struct AuthSession {
    pub user: Option<AuthUser>,
    pub token: Option<String>,
}

impl Global for AuthSession {}

pub fn init(cx: &mut App) {
    cx.set_global(AuthSession::default());
}

pub trait AuthExt {
    fn auth_user(&self) -> Option<AuthUser>;
    fn is_authenticated(&self) -> bool;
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

    fn set_session(&mut self, token: String, user: AuthUser) {
        self.api().set_token(token.clone());
        self.set_global(AuthSession {
            user: Some(user),
            token: Some(token),
        });
    }

    fn logout(&mut self) {
        self.api().clear_token();
        self.set_global(AuthSession::default());
    }
}
