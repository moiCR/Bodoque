use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{
    AnyElement, Div, Hsla, InteractiveElement, Stateful, Styled, black, px, svg, white,
};
use gpui_pages::prelude::*;

use crate::auth::AuthExt;
use crate::components::icon_button::IconButton;
use crate::pages::layout::RootLayout;
use crate::ui::UiExt;

use super::settings_state::perform_logout;

fn user_initials(name: &str) -> String {
    let mut chars = name
        .split_whitespace()
        .filter_map(|word| word.chars().next());
    match (chars.next(), chars.next()) {
        (Some(a), Some(b)) => format!("{}{}", a.to_uppercase(), b.to_uppercase()),
        (Some(_), None) => name.chars().take(2).collect::<String>().to_uppercase(),
        _ => "US".to_string(),
    }
}

struct MenuRowStyle {
    is_dark: bool,
    border: Hsla,
    title_fg: Hsla,
    muted_fg: Hsla,
}

struct MenuRowSpec {
    id: &'static str,
    icon_path: &'static str,
    icon_tint: Hsla,
    title: &'static str,
    subtitle: &'static str,
    trailing: AnyElement,
}

fn menu_row(spec: MenuRowSpec, style: &MenuRowStyle) -> Stateful<Div> {
    let hover_bg = if style.is_dark {
        white().opacity(0.06)
    } else {
        black().opacity(0.04)
    };
    div()
        .id(spec.id)
        .w_full()
        .px(px(12.))
        .py(px(10.))
        .rounded(px(16.))
        .border_1()
        .border_color(style.border.opacity(0.45))
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.))
                .child(
                    div()
                        .flex_shrink_0()
                        .size(px(34.))
                        .rounded(px(11.))
                        .bg(spec.icon_tint.opacity(0.14))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            svg()
                                .path(spec.icon_path)
                                .size(px(16.))
                                .text_color(spec.icon_tint),
                        ),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(1.))
                        .child(
                            div()
                                .text_sm()
                                .font_medium()
                                .text_color(style.title_fg)
                                .truncate()
                                .child(spec.title),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(style.muted_fg)
                                .truncate()
                                .child(spec.subtitle),
                        ),
                ),
        )
        .child(spec.trailing)
}

pub(super) fn render_settings_menu(cx: &mut Context<RootLayout>) -> AnyElement {
    let (is_dark, title_fg, muted_fg, border, accent, primary, danger, warning) = {
        let theme = cx.theme();
        let is_dark = theme.mode.is_dark();
        (
            is_dark,
            if is_dark {
                theme.primary_foreground
            } else {
                theme.foreground
            },
            theme.muted_foreground,
            theme.border,
            theme.accent,
            theme.primary,
            theme.danger,
            theme.warning,
        )
    };

    let user = cx.auth_user();
    let is_admin = user.as_ref().is_some_and(|u| u.role == "admin");
    let display_name = user
        .as_ref()
        .map(|u| u.display_name())
        .unwrap_or_else(|| "Usuario".to_string());
    let email = user.as_ref().map(|u| u.email.clone()).unwrap_or_default();
    let role_label = if is_admin { "ADMIN" } else { "STAFF" };
    let initials = user_initials(&display_name);

    let header = div()
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_base()
                        .font_semibold()
                        .text_color(title_fg)
                        .child("Ajustes"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(muted_fg)
                        .child("Cuenta, tema y acceso"),
                ),
        )
        .child(
            IconButton::new("island-settings-close", "icons/close.svg")
                .ghost()
                .pill()
                .size(px(32.))
                .icon_size(px(15.))
                .tooltip("Cerrar")
                .on_click(cx.listener(|layout, _, _, cx| {
                    layout.dock_settings.close();
                    cx.notify();
                })),
        );

    let user_card = div()
        .w_full()
        .px(px(12.))
        .py(px(10.))
        .rounded(px(16.))
        .bg(if is_dark {
            white().opacity(0.04)
        } else {
            black().opacity(0.03)
        })
        .border_1()
        .border_color(border.opacity(0.5))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .flex_shrink_0()
                .size(px(38.))
                .rounded(px(12.))
                .bg(primary.opacity(0.22))
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .font_bold()
                .text_color(accent)
                .child(initials),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(1.))
                .child(
                    div()
                        .text_sm()
                        .font_semibold()
                        .text_color(title_fg)
                        .truncate()
                        .child(display_name),
                )
                .child(div().text_xs().text_color(muted_fg).truncate().child(email)),
        )
        .child(
            div()
                .flex_shrink_0()
                .px(px(8.))
                .py(px(2.))
                .rounded(px(999.))
                .bg(accent.opacity(0.15))
                .text_xs()
                .font_medium()
                .text_color(accent)
                .child(role_label),
        );

    let theme_subtitle = if is_dark {
        "Tema oscuro activo"
    } else {
        "Tema claro activo"
    };
    let theme_icon = if is_dark {
        "icons/moon.svg"
    } else {
        "icons/sun.svg"
    };
    let theme_pill = div()
        .px(px(9.))
        .py(px(3.))
        .rounded(px(999.))
        .bg(accent.opacity(0.14))
        .text_xs()
        .font_medium()
        .text_color(accent)
        .child(if is_dark { "Oscuro" } else { "Claro" })
        .into_any_element();

    let row_style = MenuRowStyle {
        is_dark,
        border,
        title_fg,
        muted_fg,
    };

    let theme_row = menu_row(
        MenuRowSpec {
            id: "island-theme-toggle",
            icon_path: theme_icon,
            icon_tint: accent,
            title: "Apariencia",
            subtitle: theme_subtitle,
            trailing: theme_pill,
        },
        &row_style,
    )
    .on_click(|_, _, cx| {
        cx.toggle_theme_mode();
    });

    let profile_row = menu_row(
        MenuRowSpec {
            id: "island-open-profile",
            icon_path: "icons/pencil.svg",
            icon_tint: accent,
            title: "Editar perfil",
            subtitle: "Nombre, correo, usuario y contraseña",
            trailing: svg()
                .path("icons/chevron-right.svg")
                .size(px(15.))
                .text_color(muted_fg)
                .into_any_element(),
        },
        &row_style,
    )
    .on_click(cx.listener(|layout, _, window, cx| {
        layout.dock_settings.open_profile(window, cx);
    }));

    let users_row = is_admin.then(|| {
        menu_row(
            MenuRowSpec {
                id: "island-open-users",
                icon_path: "icons/user.svg",
                icon_tint: warning,
                title: "Gestionar usuarios",
                subtitle: "Crear, editar roles y desactivar cuentas",
                trailing: svg()
                    .path("icons/chevron-right.svg")
                    .size(px(15.))
                    .text_color(muted_fg)
                    .into_any_element(),
            },
            &row_style,
        )
        .on_click(cx.listener(|layout, _, _, cx| {
            layout.dock_settings.open_users(cx);
        }))
    });

    let logout_btn = div()
        .id("island-logout-btn")
        .w_full()
        .h(px(40.))
        .rounded(px(999.))
        .bg(danger.opacity(0.14))
        .border_1()
        .border_color(danger.opacity(0.28))
        .cursor_pointer()
        .hover(move |s| s.bg(danger.opacity(0.22)))
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .text_sm()
        .font_semibold()
        .text_color(danger)
        .on_click(|_, window, cx| {
            perform_logout(window, cx);
        })
        .child(
            svg()
                .path("icons/log-out.svg")
                .size(px(15.))
                .text_color(danger),
        )
        .child("Cerrar sesión");

    div()
        .size_full()
        .p(px(18.))
        .flex()
        .flex_col()
        .justify_between()
        .gap(px(10.))
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(header)
                .child(user_card)
                .child(theme_row)
                .child(profile_row)
                .children(users_row),
        )
        .child(logout_btn)
        .into_any_element()
}
