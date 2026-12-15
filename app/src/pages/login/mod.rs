use gpui_kit::component::{
    ActiveTheme as _, StyledExt as _,
    button::{Button, ButtonVariants as _},
    input::{InputEvent, InputState},
};
use gpui_kit::{
    BoxShadow, Entity, Focusable as _, InteractiveElement, StatefulInteractiveElement as _, black,
    point, px, svg, white,
};
use gpui_pages::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::ApiExt;
use crate::auth::{AuthExt, AuthUser};
use crate::components::field::{FIELD_RADIUS, integrated_field};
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
        let (is_dark, title_fg, muted_fg, accent, primary, primary_border, danger) = {
            let theme = cx.theme();
            let ui = cx.ui();
            let mode = theme.mode;
            let is_dark = mode.is_dark();
            (
                is_dark,
                if is_dark {
                    theme.primary_foreground
                } else {
                    theme.foreground
                },
                theme.muted_foreground,
                theme.accent,
                theme.primary,
                ui.primary_border(mode),
                theme.danger,
            )
        };

        let hover_bg = if is_dark {
            white().opacity(0.07)
        } else {
            black().opacity(0.05)
        };

        let theme_icon = if is_dark {
            "icons/sun.svg"
        } else {
            "icons/moon.svg"
        };

        let identifier_el = match self.identifier_input.clone() {
            Some(state) => Some(integrated_field(
                "login-identifier-field",
                "Usuario o correo",
                &state,
                false,
                window,
                &mut *cx,
            )),
            None => None,
        };

        let password_el = match self.password_input.clone() {
            Some(state) => Some(integrated_field(
                "login-password-field",
                "Contraseña",
                &state,
                true,
                window,
                &mut *cx,
            )),
            None => None,
        };

        let badge_border = primary_border
            .unwrap_or(primary)
            .opacity(if is_dark { 0.38 } else { 0.24 });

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
                    .size(px(34.))
                    .rounded(px(10.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .on_click(cx.listener(|_, _, _, cx| {
                        cx.toggle_theme_mode();
                    }))
                    .child(
                        svg()
                            .path(theme_icon)
                            .size(px(16.))
                            .text_color(muted_fg),
                    ),
            )
            .child(
                div()
                    .w(px(396.))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .size(px(56.))
                            .rounded(px(16.))
                            .bg(primary.opacity(if is_dark { 0.34 } else { 0.14 }))
                            .border_1()
                            .border_color(badge_border)
                            .shadow(vec![BoxShadow {
                                color: white().opacity(if is_dark { 0.12 } else { 0.65 }),
                                offset: point(px(0.), px(1.)),
                                blur_radius: px(2.),
                                spread_radius: px(0.),
                                inset: true,
                            }])
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                svg()
                                    .path("icons/package.svg")
                                    .size(px(26.))
                                    .text_color(if is_dark { accent } else { primary }),
                            ),
                    )
                    .child(
                        div()
                            .mt(px(18.))
                            .text_size(px(34.))
                            .line_height(px(40.))
                            .font_bold()
                            .text_color(title_fg)
                            .child("Iniciar sesión"),
                    )
                    .child(
                        div()
                            .mt(px(24.))
                            .flex()
                            .flex_col()
                            .gap(px(12.))
                            .children(identifier_el)
                            .children(password_el),
                    )
                    .when_some(self.error.as_ref(), |el, message| {
                        el.child(
                            div()
                                .mt(px(12.))
                                .rounded(px(FIELD_RADIUS))
                                .px(px(14.))
                                .py(px(10.))
                                .bg(danger.opacity(0.10))
                                .border_1()
                                .border_color(danger.opacity(0.28))
                                .text_xs()
                                .text_color(danger)
                                .child(message.clone()),
                        )
                    })
                    .child(
                        div().mt(px(16.)).child(
                            Button::new("login-submit")
                                .primary()
                                .w_full()
                                .h(px(52.))
                                .rounded(px(FIELD_RADIUS))
                                .when_some(primary_border, |b, c| {
                                    b.border_1()
                                        .border_color(c.opacity(if is_dark { 0.45 } else { 0.20 }))
                                })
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
                    ),
            )
    }
}
