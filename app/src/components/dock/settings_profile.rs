use gpui_kit::component::input::InputState;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::{AnyElement, Entity, InteractiveElement, Styled, px};
use gpui_pages::prelude::*;

use crate::components::field::integrated_field;
use crate::components::icon_button::IconButton;
use crate::pages::layout::RootLayout;

pub(super) struct ProfileViewProps {
    pub(super) name_input: Entity<InputState>,
    pub(super) lastname_input: Entity<InputState>,
    pub(super) username_input: Entity<InputState>,
    pub(super) email_input: Entity<InputState>,
    pub(super) current_password_input: Entity<InputState>,
    pub(super) new_password_input: Entity<InputState>,
    pub(super) saving: bool,
}

pub(super) fn render_settings_profile(
    props: ProfileViewProps,
    window: &mut Window,
    cx: &mut Context<RootLayout>,
) -> AnyElement {
    let (title_fg, muted_fg, border, primary, primary_fg) = {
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
            theme.primary,
            theme.primary_foreground,
        )
    };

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
                    IconButton::new("island-profile-back", "icons/arrow-left.svg")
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
                                .child("Editar perfil"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted_fg)
                                .child("Actualiza tu cuenta y contraseña"),
                        ),
                ),
        )
        .child(
            IconButton::new("island-profile-close", "icons/close.svg")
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
        "island-profile-name",
        "Nombre",
        &props.name_input,
        false,
        window,
        &mut *cx,
    );
    let lastname_field = integrated_field(
        "island-profile-lastname",
        "Apellidos",
        &props.lastname_input,
        false,
        window,
        &mut *cx,
    );
    let username_field = integrated_field(
        "island-profile-username",
        "Usuario",
        &props.username_input,
        false,
        window,
        &mut *cx,
    );
    let email_field = integrated_field(
        "island-profile-email",
        "Correo",
        &props.email_input,
        false,
        window,
        &mut *cx,
    );
    let cur_pw_field = integrated_field(
        "island-profile-current-pw",
        "Contraseña actual (opcional)",
        &props.current_password_input,
        true,
        window,
        &mut *cx,
    );
    let new_pw_field = integrated_field(
        "island-profile-new-pw",
        "Nueva contraseña (mín. 8)",
        &props.new_password_input,
        true,
        window,
        &mut *cx,
    );

    let save_btn = div()
        .id("island-profile-save")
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
                    layout.dock_settings.save_profile(window, cx);
                }))
        })
        .child(if props.saving {
            "Guardando..."
        } else {
            "Guardar cambios"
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
                .id("island-profile-scroll")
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
                .child(
                    div()
                        .w_full()
                        .pt(px(4.))
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .border_t_1()
                        .border_color(border.opacity(0.45))
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted_fg)
                                .child("Deja en blanco si no deseas cambiar tu contraseña."),
                        )
                        .child(cur_pw_field)
                        .child(new_pw_field),
                ),
        )
        .child(save_btn)
        .into_any_element()
}
