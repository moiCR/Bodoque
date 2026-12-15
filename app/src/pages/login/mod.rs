use gpui_kit::component::{
    ActiveTheme as _, Sizable as _, StyledExt as _,
    button::{Button, ButtonVariants as _},
    input::{Input, InputEvent, InputState},
};
use gpui_kit::{Entity, InteractiveElement, StatefulInteractiveElement as _, px, svg};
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
                .post_json("/auth/login", &LoginRequest { identifier, password })
                .await;

            let should_navigate = this
                .update_in(cx, |page, _window, cx| {
                    page.loading = false;
                    let mut ok = false;
                    match result {
                        Ok(res) if res.is_success() => match res.json::<LoginResponse>() {
                            Ok(login) => {
                                cx.set_session(login.token, login.user);
                                ok = true;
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
        let is_dark = theme.mode.is_dark();
        let muted_fg = theme.muted_foreground;
        let danger = theme.danger;

        let ui = cx.ui();
        let input_bg = ui.input_background(theme.mode);
        let hover_bg = ui
            .surface_hover(theme.mode)
            .unwrap_or(theme.secondary_hover);
        let primary_border = ui.primary_border(theme.mode);
        let cards_rounded = ui.cards_rounded();
        let inputs_rounded = ui.inputs_rounded();
        let buttons_rounded = ui.buttons_rounded();

        let theme_icon = if is_dark {
            "icons/sun.svg"
        } else {
            "icons/moon.svg"
        };

        div()
            .size_full()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .px_6()
            .pb_8()
            .child(
                div()
                    .id("login-theme-toggle")
                    .absolute()
                    .top_4()
                    .right_5()
                    .size(px(32.))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|s| s.bg(hover_bg))
                    .on_click(cx.listener(|_, _, _, cx| {
                        cx.toggle_theme_mode();
                    }))
                    .child(
                        svg()
                            .path(theme_icon)
                            .size(px(15.))
                            .text_color(muted_fg),
                    ),
            )
            .child(
                div()
                    .w(px(336.))
                    .flex()
                    .flex_col()
                    .gap_6()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .when_some(self.identifier_input.as_ref(), |el, state| {
                                el.child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1p5()
                                        .child(
                                            div()
                                                .pl_3()
                                                .text_xs()
                                                .font_medium()
                                                .text_color(muted_fg)
                                                .child("Usuario o correo"),
                                        )
                                        .child(
                                            Input::new(state)
                                                .large()
                                                .rounded(inputs_rounded)
                                                .px_3p5()
                                                .when_some(input_bg, |input, bg| input.bg(bg))
                                                .prefix(
                                                    div()
                                                        .pr_1p5()
                                                        .flex()
                                                        .items_center()
                                                        .child(
                                                            svg()
                                                                .path("icons/user.svg")
                                                                .size(px(15.))
                                                                .text_color(muted_fg),
                                                        ),
                                                ),
                                        ),
                                )
                            })
                            .when_some(self.password_input.as_ref(), |el, state| {
                                el.child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1p5()
                                        .child(
                                            div()
                                                .pl_3()
                                                .text_xs()
                                                .font_medium()
                                                .text_color(muted_fg)
                                                .child("Contraseña"),
                                        )
                                        .child(
                                            Input::new(state)
                                                .large()
                                                .mask_toggle()
                                                .rounded(inputs_rounded)
                                                .px_3p5()
                                                .when_some(input_bg, |input, bg| input.bg(bg))
                                                .prefix(
                                                    div()
                                                        .pr_1p5()
                                                        .flex()
                                                        .items_center()
                                                        .child(
                                                            svg()
                                                                .path("icons/lock.svg")
                                                                .size(px(15.))
                                                                .text_color(muted_fg),
                                                        ),
                                                ),
                                        ),
                                )
                            }),
                    )
                    .when_some(self.error.as_ref(), |el, message| {
                        el.child(
                            div()
                                .rounded(cards_rounded)
                                .px_4()
                                .py_2p5()
                                .bg(danger.opacity(0.10))
                                .border_1()
                                .border_color(danger.opacity(0.28))
                                .text_xs()
                                .text_color(danger)
                                .child(message.clone()),
                        )
                    })
                    .child(
                        Button::new("login-submit")
                            .primary()
                            .w_full()
                            .h(px(42.))
                            .rounded(buttons_rounded)
                            .when_some(primary_border, |b, c| b.border_1().border_color(c))
                            .label(if self.loading {
                                "Verificando..."
                            } else {
                                "Iniciar sesión"
                            })
                            .loading(self.loading)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.submit(window, cx);
                            })),
                    ),
            )
    }
}
