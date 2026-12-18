use gpui_kit::component::input::InputState;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{AnyElement, Entity, InteractiveElement, Styled, black, px, svg, white};
use gpui_pages::prelude::*;

use crate::api::users::ManagedUser;
use crate::auth::AuthExt;
use crate::components::field::integrated_field;
use crate::components::icon_button::IconButton;
use crate::pages::layout::RootLayout;
use crate::state::UserManagerExt as _;

pub(super) struct UsersListViewProps {
    pub(super) loading: bool,
    pub(super) error: Option<String>,
}

pub(super) struct UserFormViewProps {
    pub(super) editing_id: Option<String>,
    pub(super) name_input: Entity<InputState>,
    pub(super) lastname_input: Entity<InputState>,
    pub(super) username_input: Entity<InputState>,
    pub(super) email_input: Entity<InputState>,
    pub(super) password_input: Entity<InputState>,
    pub(super) role: &'static str,
    pub(super) is_active: bool,
    pub(super) saving: bool,
}

pub(super) fn render_settings_users(
    props: UsersListViewProps,
    cx: &mut Context<RootLayout>,
) -> AnyElement {
    let (is_dark, title_fg, muted_fg, border, accent, primary, primary_fg, success, danger) = {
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
            theme.primary_foreground,
            theme.success,
            theme.danger,
        )
    };

    let current_user_id = cx.auth_user().map(|u| u.id);
    let users: Vec<ManagedUser> = cx.user_manager().users();
    let has_loaded = cx.user_manager().has_loaded();

    let header = div()
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .child(
                    IconButton::new("island-users-back", "icons/arrow-left.svg")
                        .ghost()
                        .pill()
                        .size(px(32.))
                        .icon_size(px(15.))
                        .tooltip("Volver")
                        .on_click(cx.listener(|layout, _, _, cx| {
                            layout.dock_settings.go_back(cx.background_executor().now());
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_base()
                                .font_semibold()
                                .text_color(title_fg)
                                .child("Usuarios"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted_fg)
                                .child(format!("{} cuentas registradas", users.len())),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(4.))
                .child(
                    IconButton::new("island-users-refresh", "icons/rotate-ccw.svg")
                        .ghost()
                        .pill()
                        .size(px(32.))
                        .icon_size(px(15.))
                        .tooltip("Actualizar")
                        .disabled(props.loading)
                        .on_click(cx.listener(|layout, _, _, cx| {
                            layout.dock_settings.fetch_users(cx);
                        })),
                )
                .child(
                    div()
                        .id("island-users-add")
                        .h(px(32.))
                        .px(px(11.))
                        .rounded(px(999.))
                        .bg(primary)
                        .cursor_pointer()
                        .hover(move |s| s.bg(primary.opacity(0.88)))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(5.))
                        .text_xs()
                        .font_semibold()
                        .text_color(primary_fg)
                        .on_click(cx.listener(|layout, _, window, cx| {
                            layout.dock_settings.open_user_form(None, window, cx);
                        }))
                        .child(
                            svg()
                                .path("icons/plus.svg")
                                .size(px(13.))
                                .text_color(primary_fg),
                        )
                        .child("Nuevo"),
                )
                .child(
                    IconButton::new("island-users-close", "icons/close.svg")
                        .ghost()
                        .pill()
                        .size(px(32.))
                        .icon_size(px(15.))
                        .tooltip("Cerrar")
                        .on_click(cx.listener(|layout, _, _, cx| {
                            layout.dock_settings.close(cx.background_executor().now());
                            cx.notify();
                        })),
                ),
        );

    let mut list = div()
        .id("island-users-scroll")
        .flex_1()
        .min_h_0()
        .overflow_y_scrollbar()
        .pr(px(4.))
        .flex()
        .flex_col()
        .gap(px(8.));

    if props.loading && !has_loaded {
        for _ in 0..4 {
            list = list.child(
                div()
                    .w_full()
                    .px(px(12.))
                    .py(px(11.))
                    .rounded(px(16.))
                    .border_1()
                    .border_color(border.opacity(0.45))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.))
                    .child(Skeleton::new().size(px(34.)).rounded(px(11.)))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .child(Skeleton::new().w(px(140.)).h(px(13.)).rounded(px(5.)))
                            .child(Skeleton::new().w(px(190.)).h(px(10.)).rounded(px(5.))),
                    ),
            );
        }
    } else if let Some(err) = props.error.filter(|_| users.is_empty()) {
        list = list.child(
            div()
                .w_full()
                .py(px(28.))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.))
                .child(div().text_sm().font_medium().text_color(danger).child(err)),
        );
    } else {
        let hover_bg = if is_dark {
            white().opacity(0.05)
        } else {
            black().opacity(0.035)
        };
        for (idx, user) in users.into_iter().enumerate() {
            let is_self = current_user_id.as_deref() == Some(user.id.as_str());
            let is_admin_row = user.role == "admin";
            let role_label = if is_admin_row { "Admin" } else { "Staff" };
            let role_color = if is_admin_row { accent } else { muted_fg };
            let user_for_edit = user.clone();
            let subtitle = format!("@{} · {}", user.username, user.email);

            list = list.child(
                div()
                    .id(("island-user-row", idx))
                    .w_full()
                    .px(px(12.))
                    .py(px(10.))
                    .rounded(px(16.))
                    .bg(if is_dark {
                        white().opacity(0.025)
                    } else {
                        black().opacity(0.02)
                    })
                    .border_1()
                    .border_color(border.opacity(0.48))
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(10.))
                    .opacity(if user.is_active { 1.0 } else { 0.62 })
                    .on_click(cx.listener(move |layout, _, window, cx| {
                        layout.dock_settings.open_user_form(
                            Some(user_for_edit.clone()),
                            window,
                            cx,
                        );
                    }))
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
                                    .bg(primary.opacity(0.18))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_xs()
                                    .font_bold()
                                    .text_color(accent)
                                    .child(user.initials()),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(6.))
                                            .child(
                                                div()
                                                    .min_w_0()
                                                    .truncate()
                                                    .text_sm()
                                                    .font_medium()
                                                    .text_color(title_fg)
                                                    .child(user.display_name()),
                                            )
                                            .when(is_self, |el| {
                                                el.child(
                                                    div()
                                                        .flex_shrink_0()
                                                        .px(px(6.))
                                                        .py(px(1.))
                                                        .rounded(px(999.))
                                                        .bg(success.opacity(0.14))
                                                        .text_xs()
                                                        .text_color(success)
                                                        .child("Tú"),
                                                )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .w_full()
                                            .truncate()
                                            .text_xs()
                                            .text_color(muted_fg)
                                            .child(subtitle),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                div()
                                    .px(px(7.))
                                    .py(px(2.))
                                    .rounded(px(999.))
                                    .bg(role_color.opacity(0.14))
                                    .text_xs()
                                    .font_medium()
                                    .text_color(role_color)
                                    .child(role_label),
                            )
                            .when(!user.is_active, |el| {
                                el.child(
                                    div()
                                        .px(px(7.))
                                        .py(px(2.))
                                        .rounded(px(999.))
                                        .bg(danger.opacity(0.14))
                                        .text_xs()
                                        .text_color(danger)
                                        .child("Inactivo"),
                                )
                            })
                            .child(
                                svg()
                                    .path("icons/pencil.svg")
                                    .size(px(13.))
                                    .text_color(muted_fg),
                            ),
                    ),
            );
        }
    }

    div()
        .size_full()
        .p(px(18.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(header)
        .child(list)
        .into_any_element()
}

pub(super) fn render_settings_user_form(
    props: UserFormViewProps,
    window: &mut Window,
    cx: &mut Context<RootLayout>,
) -> AnyElement {
    let (title_fg, muted_fg, border, accent, primary, primary_fg, success, danger) = {
        let theme = cx.theme();
        let is_dark = theme.mode.is_dark();
        (
            if is_dark {
                theme.primary_foreground
            } else {
                theme.foreground
            },
            theme.muted_foreground,
            theme.border,
            theme.accent,
            theme.primary,
            theme.primary_foreground,
            theme.success,
            theme.danger,
        )
    };

    let is_edit = props.editing_id.is_some();
    let is_self = cx
        .auth_user()
        .is_some_and(|u| props.editing_id.as_deref() == Some(u.id.as_str()));

    let header = div()
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .child(
                    IconButton::new("island-user-form-back", "icons/arrow-left.svg")
                        .ghost()
                        .pill()
                        .size(px(32.))
                        .icon_size(px(15.))
                        .tooltip("Volver")
                        .disabled(props.saving)
                        .on_click(cx.listener(|layout, _, _, cx| {
                            layout.dock_settings.go_back(cx.background_executor().now());
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_base()
                                .font_semibold()
                                .text_color(title_fg)
                                .child(if is_edit {
                                    "Editar usuario"
                                } else {
                                    "Nuevo usuario"
                                }),
                        )
                        .child(div().text_xs().text_color(muted_fg).child(if is_self {
                            "No puedes desactivarte ni quitarte admin"
                        } else {
                            "Acceso y rol dentro de Bodoque"
                        })),
                ),
        )
        .child(
            IconButton::new("island-user-form-close", "icons/close.svg")
                .ghost()
                .pill()
                .size(px(32.))
                .icon_size(px(15.))
                .tooltip("Cerrar")
                .disabled(props.saving)
                .on_click(cx.listener(|layout, _, _, cx| {
                    layout.dock_settings.close(cx.background_executor().now());
                    cx.notify();
                })),
        );

    let name_field = integrated_field(
        "island-user-name",
        "Nombre",
        &props.name_input,
        false,
        window,
        &mut *cx,
    );
    let lastname_field = integrated_field(
        "island-user-lastname",
        "Apellidos",
        &props.lastname_input,
        false,
        window,
        &mut *cx,
    );
    let username_field = integrated_field(
        "island-user-username",
        "Usuario",
        &props.username_input,
        false,
        window,
        &mut *cx,
    );
    let email_field = integrated_field(
        "island-user-email",
        "Correo",
        &props.email_input,
        false,
        window,
        &mut *cx,
    );
    let password_label = if is_edit {
        "Nueva contraseña (opcional)"
    } else {
        "Contraseña (mín. 8)"
    };
    let password_field = integrated_field(
        "island-user-password",
        password_label,
        &props.password_input,
        true,
        window,
        &mut *cx,
    );

    let staff_selected = props.role == "staff";
    let admin_selected = props.role == "admin";

    let role_row = div()
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .child(
            div()
                .text_xs()
                .font_medium()
                .text_color(muted_fg)
                .child("Rol"),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(6.))
                .child(
                    div()
                        .id("island-user-role-staff")
                        .px(px(12.))
                        .py(px(6.))
                        .rounded(px(999.))
                        .bg(if staff_selected {
                            accent.opacity(0.22)
                        } else {
                            border.opacity(0.35)
                        })
                        .border_1()
                        .border_color(if staff_selected {
                            accent.opacity(0.55)
                        } else {
                            border.opacity(0.5)
                        })
                        .text_xs()
                        .font_semibold()
                        .text_color(if staff_selected { accent } else { muted_fg })
                        .when(!is_self && !props.saving, |el| {
                            el.cursor_pointer()
                                .on_click(cx.listener(|layout, _, _, cx| {
                                    if let Some(f) = layout.dock_settings.user_form.as_mut() {
                                        f.role = "staff";
                                        cx.notify();
                                    }
                                }))
                        })
                        .child("Staff"),
                )
                .child(
                    div()
                        .id("island-user-role-admin")
                        .px(px(12.))
                        .py(px(6.))
                        .rounded(px(999.))
                        .bg(if admin_selected {
                            accent.opacity(0.22)
                        } else {
                            border.opacity(0.35)
                        })
                        .border_1()
                        .border_color(if admin_selected {
                            accent.opacity(0.55)
                        } else {
                            border.opacity(0.5)
                        })
                        .text_xs()
                        .font_semibold()
                        .text_color(if admin_selected { accent } else { muted_fg })
                        .when(!props.saving, |el| {
                            el.cursor_pointer()
                                .on_click(cx.listener(|layout, _, _, cx| {
                                    if let Some(f) = layout.dock_settings.user_form.as_mut() {
                                        f.role = "admin";
                                        cx.notify();
                                    }
                                }))
                        })
                        .child("Admin"),
                ),
        );

    let active_row = is_edit.then(|| {
        let tone = if props.is_active { success } else { danger };
        div()
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_xs()
                    .font_medium()
                    .text_color(muted_fg)
                    .child("Estado de cuenta"),
            )
            .child(
                div()
                    .id("island-user-active-toggle")
                    .px(px(12.))
                    .py(px(6.))
                    .rounded(px(999.))
                    .bg(tone.opacity(0.16))
                    .border_1()
                    .border_color(tone.opacity(0.35))
                    .text_xs()
                    .font_semibold()
                    .text_color(tone)
                    .when(!is_self && !props.saving, |el| {
                        el.cursor_pointer()
                            .on_click(cx.listener(|layout, _, _, cx| {
                                if let Some(f) = layout.dock_settings.user_form.as_mut() {
                                    f.is_active = !f.is_active;
                                    cx.notify();
                                }
                            }))
                    })
                    .child(if props.is_active {
                        "Activa"
                    } else {
                        "Inactiva"
                    }),
            )
    });

    let save_btn = div()
        .id("island-user-save")
        .w_full()
        .h(px(40.))
        .rounded(px(999.))
        .bg(primary.opacity(if props.saving { 0.55 } else { 1.0 }))
        .flex()
        .items_center()
        .justify_center()
        .text_sm()
        .font_semibold()
        .text_color(primary_fg)
        .when(!props.saving, |el| {
            el.cursor_pointer()
                .hover(move |s| s.bg(primary.opacity(0.88)))
                .on_click(cx.listener(|layout, _, window, cx| {
                    layout.dock_settings.save_user(window, cx);
                }))
        })
        .child(if props.saving {
            "Guardando..."
        } else if is_edit {
            "Guardar usuario"
        } else {
            "Crear usuario"
        });

    div()
        .size_full()
        .p(px(18.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(header)
        .child(
            div()
                .id("island-user-form-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .pr(px(4.))
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(
                    div()
                        .w_full()
                        .grid()
                        .grid_cols(2)
                        .gap(px(8.))
                        .child(name_field)
                        .child(lastname_field),
                )
                .child(username_field)
                .child(email_field)
                .child(password_field)
                .child(role_row)
                .children(active_row),
        )
        .child(save_btn)
        .into_any_element()
}
