use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{Entity, Focusable as _};
use gpui_pages::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::ApiExt;
use crate::auth::{AuthExt, AuthUser};
use crate::state::{NotificationExt as _, NotificationType};

mod view;

#[derive(Serialize)]
struct LoginRequest {
    identifier: String,
    password: String,
}

#[derive(Deserialize)]
struct LoginResponse {
    token: String,
    user: AuthUser,
}

#[derive(Deserialize)]
struct ApiErrorResponse {
    error: String,
}

pub struct LoginPage {
    pub(super) identifier_input: Option<Entity<InputState>>,
    pub(super) password_input: Option<Entity<InputState>>,
    _subscriptions: Vec<gpui::Subscription>,
    pub(super) loading: bool,
}

impl LoginPage {
    pub(super) fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.loading {
            return;
        }

        let identifier = self
            .identifier_input
            .as_ref()
            .map(|input| input.read(cx).value().trim().to_string())
            .unwrap_or_default();
        let password = self
            .password_input
            .as_ref()
            .map(|input| input.read(cx).value().to_string())
            .unwrap_or_default();

        if identifier.is_empty() || password.is_empty() {
            cx.send_notification(
                NotificationType::Error,
                "Campos requeridos",
                "Ingresa tu usuario y contraseña",
            );
            return;
        }

        self.loading = true;
        cx.notify();

        let api = cx.api();
        cx.spawn_in(window, async move |this, cx| {
            let result = api
                .post_json("/auth/login", &LoginRequest { identifier, password })
                .await;

            let should_navigate = this
                .update_in(cx, |page, _window, cx| {
                    page.loading = false;
                    let mut ok = false;
                    match result {
                        Ok(res) if res.is_success() => match res.json::<LoginResponse>() {
                            Ok(login) => {
                                let welcome = format!("Bienvenido, {}", login.user.display_name());
                                cx.set_session(login.token, login.user);
                                cx.send_notification(
                                    NotificationType::Success,
                                    "Sesión iniciada",
                                    welcome,
                                );
                                ok = true;
                            }
                            Err(_) => {
                                cx.send_notification(
                                    NotificationType::Error,
                                    "Error al iniciar sesión",
                                    "Respuesta inválida del servidor",
                                );
                            }
                        },
                        Ok(res) => {
                            let msg = res
                                .json::<ApiErrorResponse>()
                                .map(|e| e.error)
                                .unwrap_or_else(|_| "No se pudo iniciar sesión".into());
                            cx.send_notification(
                                NotificationType::Error,
                                "Error al iniciar sesión",
                                msg,
                            );
                        }
                        Err(err) => {
                            cx.send_notification(
                                NotificationType::Error,
                                "Error de conexión",
                                format!("{err}"),
                            );
                        }
                    }
                    cx.notify();
                    ok
                })
                .unwrap_or(false);

            if should_navigate {
                let _ = cx.update(|window, cx| {
                    if let Some(manager) = router(window, cx) {
                        manager.update(cx, |m, cx| {
                            let _ = m.replace("/", cx);
                        });
                    }
                });
            }
        })
        .detach();
    }
}

impl Page for LoginPage {
    fn new(_: &mut Context<Self>) -> Self {
        Self {
            identifier_input: None,
            password_input: None,
            _subscriptions: Vec::new(),
            loading: false,
        }
    }

    fn options() -> PageOptions {
        PageOptions::default().title("Iniciar sesión")
    }

    fn on_mount(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.identifier_input.is_some() {
            return;
        }

        let identifier_input = cx.new(|cx| InputState::new(window, cx));
        let password_input = cx.new(|cx| InputState::new(window, cx).masked(true));

        let password_for_enter = password_input.clone();
        let sub_identifier = cx.subscribe_in(
            &identifier_input,
            window,
            move |_, _, event: &InputEvent, window, cx| match event {
                InputEvent::PressEnter { .. } => {
                    let focus_handle = password_for_enter.read(cx).focus_handle(cx);
                    focus_handle.focus(window, cx);
                }
                InputEvent::Focus | InputEvent::Blur => {
                    cx.notify();
                }
                _ => {}
            },
        );

        let sub_password = cx.subscribe_in(
            &password_input,
            window,
            |this, _, event: &InputEvent, window, cx| match event {
                InputEvent::PressEnter { .. } => {
                    this.submit(window, cx);
                }
                InputEvent::Focus | InputEvent::Blur => {
                    cx.notify();
                }
                _ => {}
            },
        );

        self.identifier_input = Some(identifier_input);
        self.password_input = Some(password_input);
        self._subscriptions.push(sub_identifier);
        self._subscriptions.push(sub_password);
        cx.notify();
    }

    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        view::render_login(self, window, cx)
    }
}
