use gpui_kit::component::{
    ActiveTheme as _, StyledExt as _,
    button::{Button, ButtonVariants as _},
    input::{Input, InputEvent, InputState},
};
use gpui_kit::{Entity, px};
use gpui_pages::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::ApiExt;
use crate::auth::{AuthExt, AuthUser};
use crate::ui::UiExt;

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
    identifier_input: Option<Entity<InputState>>,
    password_input: Option<Entity<InputState>>,
    _subscriptions: Vec<gpui::Subscription>,
    error: Option<String>,
    loading: bool,
}

impl LoginPage {
    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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
            self.error = Some("Ingresa tu usuario y contraseña".into());
            cx.notify();
            return;
        }

        self.loading = true;
        self.error = None;
        cx.notify();

        let api = cx.api();
        cx.spawn_in(window, async move |this, cx| {
            let result = api
                .post_json(
                    "/auth/login",
                    &LoginRequest {
                        identifier,
                        password,
                    },
                )
                .await;

            let _ = this.update_in(cx, |page, window, cx| {
                page.loading = false;
                match result {
                    Ok(res) if res.is_success() => match res.json::<LoginResponse>() {
                        Ok(login) => {
                            cx.set_session(login.token, login.user);
                            if let Some(manager) = router(window, cx) {
                                manager.update(cx, |m, cx| {
                                    let _ = m.replace("/", cx);
                                });
                            }
                        }
                        Err(_) => {
                            page.error = Some("Respuesta inválida del servidor".into());
                        }
                    },
                    Ok(res) => {
                        let msg = res
                            .json::<ApiErrorResponse>()
                            .map(|e| e.error)
                            .unwrap_or_else(|_| "No se pudo iniciar sesión".into());
                        page.error = Some(msg);
                    }
                    Err(err) => {
                        page.error = Some(format!("Error de conexión: {err}"));
                    }
                }
                cx.notify();
            });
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
            error: None,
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

        let identifier_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Usuario o correo"));
        let password_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Contraseña")
                .masked(true)
        });

        let sub = cx.subscribe_in(
            &password_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.submit(window, cx);
                }
            },
        );

        self.identifier_input = Some(identifier_input);
        self.password_input = Some(password_input);
        self._subscriptions.push(sub);
        cx.notify();
    }

    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let border = theme.border;
        let muted_fg = theme.muted_foreground;
        let danger = theme.danger;
        let card_bg = theme.popover;
        let input_bg = cx.ui().input_background(theme.mode);
        let cards_rounded = cx.ui().cards_rounded();
        let inputs_rounded = cx.ui().inputs_rounded();
        let buttons_rounded = cx.ui().buttons_rounded();

        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .child(
                div()
                    .w(px(360.))
                    .p_6()
                    .rounded(cards_rounded)
                    .border_1()
                    .border_color(border)
                    .bg(card_bg)
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().text_xl().font_semibold().child("Bodoque"))
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(muted_fg)
                                    .child("Inicia sesión para continuar"),
                            ),
                    )
                    .when_some(self.identifier_input.as_ref(), |el, state| {
                        el.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted_fg)
                                        .child("Usuario o correo"),
                                )
                                .child(
                                    Input::new(state)
                                        .rounded(inputs_rounded)
                                        .when_some(input_bg, |input, bg| input.bg(bg)),
                                ),
                        )
                    })
                    .when_some(self.password_input.as_ref(), |el, state| {
                        el.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(div().text_xs().text_color(muted_fg).child("Contraseña"))
                                .child(
                                    Input::new(state)
                                        .mask_toggle()
                                        .rounded(inputs_rounded)
                                        .when_some(input_bg, |input, bg| input.bg(bg)),
                                ),
                        )
                    })
                    .when_some(self.error.as_ref(), |el, message| {
                        el.child(div().text_sm().text_color(danger).child(message.clone()))
                    })
                    .child(
                        Button::new("login-submit")
                            .primary()
                            .label("Iniciar sesión")
                            .loading(self.loading)
                            .rounded(buttons_rounded)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.submit(window, cx);
                            })),
                    ),
            )
    }
}
