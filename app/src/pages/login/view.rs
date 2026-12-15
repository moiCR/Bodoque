use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{
    AnyElement, BoxShadow, InteractiveElement, StatefulInteractiveElement as _, black, point, px,
    svg, white,
};
use gpui_pages::prelude::*;

use crate::components::field::{FIELD_RADIUS, integrated_field};
use crate::ui::UiExt;

use super::LoginPage;

pub(super) fn render_login(
    page: &LoginPage,
    window: &mut Window,
    cx: &mut Context<LoginPage>,
) -> AnyElement {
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

    let identifier_el = match page.identifier_input.clone() {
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

    let password_el = match page.password_input.clone() {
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
                .child(svg().path(theme_icon).size(px(16.)).text_color(muted_fg)),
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
                .when_some(page.error.as_ref(), |el, message| {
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
                            .label(if page.loading {
                                "Verificando..."
                            } else {
                                "Iniciar sesión"
                            })
                            .loading(page.loading)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.submit(window, cx);
                            })),
                    ),
                ),
        )
        .into_any_element()
}
